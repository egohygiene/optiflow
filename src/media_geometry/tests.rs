use super::*;
fn request()->Request {
    Request{schema:REQUEST_SCHEMA.into(),source:SourceGeometry{width:1280,height:720,
        sample_aspect_ratio:Ratio{numerator:1,denominator:1},rotation_degrees:0},
        operation:Operation::Cover{canvas:Size{width:576,height:1024},anchor:Anchor::Center,
            offset_x:0,offset_y:0,rounding:Rounding::AlignedEdges},
        alignment:Alignment{width:16,height:16},allow_upscale:true,allow_aspect_distortion:true,scaler:"lanczos".into()}
}
#[test]
fn reference_case_records_even_crop_and_exact_rounding_distortion() {
    let p=resolve(&request()).unwrap();let v=&p.payload;
    assert_eq!(v.crop,Rectangle{x:438,y:0,width:404,height:720});
    assert_eq!(v.scaling_aspect_adjustment,Ratio{numerator:405,denominator:404});
    assert_eq!(v.requested_aspect_adjustment,Some(Ratio{numerator:404,denominator:405}));
    assert!(v.upscaling && v.ffmpeg_filter.contains("crop=404:720:438:0"));
    assert!(!v.provider_invoked && !v.native_qualified && !v.source_mutation);p.validate().unwrap();
}
#[test]
fn exact_aspect_uses_a_smaller_aligned_crop_without_distortion() {
    let mut r=request();r.allow_aspect_distortion=false;
    if let Operation::Cover{rounding,..}=&mut r.operation {*rounding=Rounding::ExactAspect;}
    let p=resolve(&r).unwrap();
    assert_eq!(p.payload.crop,Rectangle{x:442,y:8,width:396,height:704});
    assert_eq!(p.payload.scaling_aspect_adjustment,Ratio{numerator:1,denominator:1});
}
#[test]
fn rounding_and_upscaling_require_independent_permissions() {
    let mut r=request();r.allow_aspect_distortion=false;assert!(resolve(&r).is_err());
    r.allow_aspect_distortion=true;r.allow_upscale=false;assert!(resolve(&r).is_err());
}
#[test]
fn contain_preserves_aspect_and_records_every_padding_edge() {
    let mut r=request();r.allow_upscale=false;r.allow_aspect_distortion=false;
    r.operation=Operation::Contain{canvas:Size{width:576,height:1024},anchor:Anchor::Center,
        offset_x:0,offset_y:0,background:Background{red:0,green:0,blue:0}};
    let p=resolve(&r).unwrap();
    assert_eq!(p.payload.scaled,Size{width:576,height:324});
    assert_eq!(p.payload.padding,[0,350,0,350]);
    assert!(p.payload.ffmpeg_filter.contains("pad=576:1024:0:350:color=0x000000"));
}
#[test]
fn explicit_crop_and_offsets_never_clamp_out_of_bounds() {
    let mut r=request();
    if let Operation::Cover{offset_x,..}=&mut r.operation {*offset_x=-440;}
    assert!(resolve(&r).is_err());
    r.operation=Operation::Crop{rectangle:Rectangle{x:1,y:0,width:404,height:720},output:None};
    assert!(resolve(&r).is_err());
    r.operation=Operation::Crop{rectangle:Rectangle{x:438,y:0,width:404,height:720},output:None};
    r.alignment=Alignment{width:2,height:2};
    assert_eq!(resolve(&r).unwrap().payload.canvas,Size{width:404,height:720});
}
#[test]
fn unsupported_sar_rotation_odd_dimensions_and_alignment_refuse() {
    for source in [
        SourceGeometry{sample_aspect_ratio:Ratio{numerator:4,denominator:3},..request().source},
        SourceGeometry{rotation_degrees:90,..request().source},
        SourceGeometry{width:1279,..request().source},
    ] {let mut r=request();r.source=source;assert!(resolve(&r).is_err());}
    let mut r=request();r.alignment.width=3;assert!(resolve(&r).is_err());
}
#[test]
fn native_aspect_crop_preserves_pixels_and_reports_requested_aspect_adjustment() {
    let mut r=request();r.allow_aspect_distortion=false;r.allow_upscale=false;r.alignment=Alignment{width:2,height:2};
    r.operation=Operation::AspectCrop{aspect:Ratio{numerator:9,denominator:16},anchor:Anchor::Center,
        offset_x:2,offset_y:0,rounding:Rounding::AlignedEdges};
    let p=resolve(&r).unwrap();assert_eq!(p.payload.crop.x,440);
    assert_eq!(p.payload.canvas,Size{width:404,height:720});
    assert!(!p.payload.upscaling);
}
#[test]
fn request_and_plan_are_closed_and_subject_specific() {
    let r=request();let p=resolve(&r).unwrap();
    assert!(Request::from_json_slice(&serde_json::to_vec(&r).unwrap()).is_ok());
    let mut changed=p.clone();changed.payload.crop.x+=2;assert!(changed.validate().is_err());
    let mut raw=serde_json::to_value(&r).unwrap();raw["operation"]["filter"]="movie=/private".into();
    assert!(Request::from_json_slice(&serde_json::to_vec(&raw).unwrap()).is_err());
    let mut changed=r;changed.source.width=1920;
    assert_ne!(resolve(&changed).unwrap().plan_digest,p.plan_digest);
}
