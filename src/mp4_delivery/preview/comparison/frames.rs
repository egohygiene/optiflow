use super::*;
use crate::png_candidate::PngFacts;
use crate::png_validation::{ByteValidationLimits,validate_png_source};

#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FramePair {
    pub preview_ordinal:u64,pub original_ordinal:u64,
    pub original_start:container::Time,pub preview_start:container::Time,pub duration:container::Time,
    pub reference_yuv420p_sha256:String,pub candidate_yuv420p_sha256:String,
    pub decoded_frame_hashes_equal:bool,
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Raster {
    pub name:String,pub role:String,pub ordinal:u64,pub digest:EvidenceDigest,pub bytes:u64,pub png:PngFacts,
}
/// Expected decoded reference grid, derived from the independently observed
/// preview raster and the original source window. This is an expectation for
/// the shared parser, not a newly observed/accepted media container.
pub(super) fn reference_track(window:&Window,candidate:&container::TrackSummary)->Result<container::TrackSummary>{
    let origin=container::Time::new(i128::from(window.start_milliseconds),1000)?;
    let mut track=candidate.clone();
    let mut clocks=Vec::with_capacity(usize::try_from(window.frame_count)?);
    for n in 0..window.frame_count{
        let offset=container::Time::new(i128::from(window.frame_period.numerator).checked_mul(i128::from(n))
            .context("reference clock overflow")?,window.frame_period.denominator)?;
        clocks.push((origin.add(offset)?,window.frame_period));
    }
    track.presentation_start=origin;track.presentation_end=origin.add(window.duration)?;
    track.edit_start=origin;track.edit_duration=window.duration;
    track.presentation_digest=digest(&clocks)?;Ok(track)
}
pub(super) fn pair(
    window:&Window,reference:&[complete::DecodedFrameRow],candidate:&[complete::DecodedFrameRow],
)->Result<Vec<FramePair>> {
    ensure!(reference.len() as u64==window.frame_count&&candidate.len()==reference.len(),
        "reference/candidate complete frame membership differs");
    let origin=container::Time::new(i128::from(window.start_milliseconds),1000)?;
    let mut result=Vec::with_capacity(reference.len());
    for (ordinal,(a,b)) in reference.iter().zip(candidate).enumerate(){
        ensure!(a.0==origin.add(b.0)?&&a.1==b.1&&a.2==b.2,"reference/candidate original-relative clock alignment or raster sizes differ");
        ensure!(b.1==window.frame_period&&b.0==container::Time::new(
            i128::from(window.frame_period.numerator).checked_mul(i128::try_from(ordinal)?)
                .context("paired frame clock overflow")?,window.frame_period.denominator)?,
            "paired frame does not match the selected CFR window");
        result.push(FramePair{preview_ordinal:ordinal as u64,
            original_ordinal:window.first_frame.checked_add(ordinal as u64).context("original frame overflow")?,
            original_start:a.0,preview_start:b.0,duration:a.1,
            reference_yuv420p_sha256:a.3.clone(),candidate_yuv420p_sha256:b.3.clone(),
            decoded_frame_hashes_equal:a.3==b.3});
    }Ok(result)
}
pub(super) fn png(name:&str,role:&str,ordinal:u64,bytes:&[u8],plan:&Plan)->Result<Raster>{
    ensure!(bytes.len() as u64<=plan.payload.maximum_png_bytes,"review PNG exceeds its capture bound");
    let pixels=u64::from(plan.payload.preview.payload.geometry.payload.canvas.width)
        *u64::from(plan.payload.preview.payload.geometry.payload.canvas.height);
    let decoded=usize::try_from(pixels.checked_mul(4).context("PNG decoded bound overflow")?)?;
    let limits=ByteValidationLimits{source_bytes:usize::try_from(plan.payload.maximum_png_bytes)?,
        candidate_bytes:usize::try_from(plan.payload.maximum_png_bytes)?,decoded_bytes_per_image:decoded,
        chunks_per_image:4096,decoder_allocation_bytes:decoded.checked_mul(2)
            .and_then(|v|v.checked_add(1_048_576)).context("PNG allocation bound overflow")?};
    let observed=validate_png_source(bytes,limits).map_err(|_|anyhow::anyhow!(
        "review PNG independent structure/checksum/complete-decode admission refused"))?;
    let g=&plan.payload.preview.payload.geometry.payload.canvas;
    ensure!(observed.width==g.width&&observed.height==g.height&&observed.bit_depth==8
        &&observed.color_type==2&&observed.frames==1&&observed.complete_decode
        &&!observed.animation_chunks&&!observed.unknown_unsafe_to_copy_chunks,
        "review PNG geometry/precision/frame scope differs");
    Ok(Raster{name:name.into(),role:role.into(),ordinal,digest:hash(bytes),bytes:bytes.len() as u64,png:observed})
}

pub(super) fn review_html(plan:&Plan,pairs:&[FramePair])->Result<Vec<u8>>{
    let p=&plan.payload;let g=&p.preview.payload.geometry.payload;
    ensure!(pairs.len() as u64==p.preview.payload.window.frame_count,"HTML review frame membership differs");
    let equal=pairs.iter().filter(|v|v.decoded_frame_hashes_equal).count();
    // Only fixed markup and bounded numeric identities are interpolated.
    // Relative images have fixed names derived from validated ordinals.
    let mut html=String::from("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src 'self'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'\"><title>Geometry preview comparison</title><style>body{margin:0;background:#11131a;color:#eef1f8;font:16px/1.6 system-ui,sans-serif}main{max-width:1100px;margin:auto;padding:32px 20px}h1{line-height:1.2;font-size:clamp(28px,5vw,44px)}p{max-width:78ch}.badge{display:inline-block;padding:4px 12px;border:1px solid #d6b15f;border-radius:20px;color:#ffe2a3}section{margin-top:36px}.pair{display:grid;grid-template-columns:1fr 1fr;gap:16px}figure{margin:0;background:#1b1f2b;border:1px solid #394153;border-radius:12px;overflow:hidden}figcaption{padding:12px 16px}img{display:block;width:100%;height:auto;background:#090b10}small{color:#c1c9da}footer{margin-top:40px;border-top:1px solid #394153;padding-top:20px}@media(max-width:640px){.pair{grid-template-columns:1fr}}</style></head><body><main><span class=\"badge\">Visual review needed</span><h1>Geometry preview comparison</h1>");
    html.push_str(&format!("<p>{} compared frames · {} equal decoded-frame hashes · {} changed. Pixel differences can result from lossy encoding; these counts are not a quality score.</p><p>Source {} × {} → preview {} × {}. Both images use the same explicit BT.709-to-RGB8 display conversion.</p>",
        pairs.len(),equal,pairs.len()-equal,g.request.source.width,g.request.source.height,g.canvas.width,g.canvas.height));
    for ordinal in &p.request.frame_ordinals{
        let row=pairs.get(usize::try_from(*ordinal)?).context("HTML review ordinal absent")?;
        html.push_str(&format!("<section><h2>Preview frame {} · original frame {}</h2><p><small>Original time {}/{} seconds; preview time {}/{} seconds.</small></p><div class=\"pair\"><figure><figcaption>Transformed source reference</figcaption><img src=\"reference-{:04}.png\" alt=\"Transformed source reference at original frame {}\"></figure><figure><figcaption>Encoded preview candidate</figcaption><img src=\"candidate-{:04}.png\" alt=\"Encoded preview at frame {}\"></figure></div></section>",
            row.preview_ordinal,row.original_ordinal,row.original_start.numerator,row.original_start.denominator,
            row.preview_start.numerator,row.preview_start.denominator,ordinal,row.original_ordinal,ordinal,row.preview_ordinal));
    }
    html.push_str("<footer><p>The original and retained preview stay separate. This page records selected review frames and decoded-frame hashes. Creative approval, backend qualification, exact audio equivalence and permission to replace or publish remain separate.</p><p>Keep this page and its images together in your private comparison folder.</p></footer></main></body></html>");
    ensure!(html.len()<=HTML_BYTES,"comparison HTML exceeds bound");Ok(html.into_bytes())
}
