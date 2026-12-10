//! Integer-only source-specific geometry preparation. No media/provider I/O.
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use crate::domain::EvidenceDigest;
use crate::mp4_delivery::digest;

pub const REQUEST_SCHEMA: &str = "optiflow.media-geometry-request.v1";
pub const PLAN_SCHEMA: &str = "optiflow.media-geometry-plan.v1";
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ratio { pub numerator:u64, pub denominator:u64 }
impl Ratio {
    fn new(n:u64,d:u64)->Result<Self> {
        ensure!(n>0 && d>0,"positive geometry ratio required");
        let g=gcd(n,d);Ok(Self{numerator:n/g,denominator:d/g})
    }
    fn input(self)->Result<Self> {
        ensure!(self.numerator<=65_536 && self.denominator<=65_536,"geometry ratio exceeds bound");
        Self::new(self.numerator,self.denominator)
    }
}
fn gcd(mut a:u64,mut b:u64)->u64 { while b!=0 {let r=a%b;a=b;b=r;} a }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Size { pub width:u32,pub height:u32 }
impl Size {
    fn validate(self)->Result<()> {
        ensure!((2..=8192).contains(&self.width) && (2..=8192).contains(&self.height)
            && self.width.is_multiple_of(2) && self.height.is_multiple_of(2),
            "initial geometry requires even 2..8192 pixel dimensions");
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceGeometry {
    pub width:u32,pub height:u32,pub sample_aspect_ratio:Ratio,pub rotation_degrees:u16,
}
impl SourceGeometry {
    fn size(self)->Size { Size{width:self.width,height:self.height} }
    fn validate(self)->Result<()> {
        self.size().validate()?;
        ensure!(self.rotation_degrees==0 && self.sample_aspect_ratio.input()?==Ratio::new(1,1)?,
            "initial geometry refuses rotated/anamorphic input; no implicit autorotation or SAR normalization");
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rectangle { pub x:u32,pub y:u32,pub width:u32,pub height:u32 }
impl Rectangle {
    fn validate(self,source:Size)->Result<()> {
        self.size().validate()?;
        ensure!(self.x.is_multiple_of(2) && self.y.is_multiple_of(2)
            && self.x.checked_add(self.width).is_some_and(|n|n<=source.width)
            && self.y.checked_add(self.height).is_some_and(|n|n<=source.height),
            "crop must be in-bounds and chroma-aligned; no implicit clamp");
        Ok(())
    }
    fn size(self)->Size {Size{width:self.width,height:self.height}}
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Anchor {
    TopLeft,TopCenter,TopRight,CenterLeft,Center,CenterRight,BottomLeft,BottomCenter,BottomRight,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Rounding { ExactAspect,AlignedEdges }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Background {pub red:u8,pub green:u8,pub blue:u8}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub enum Operation {
    Crop { rectangle:Rectangle, output:Option<Size> },
    AspectCrop { aspect:Ratio,anchor:Anchor,offset_x:i32,offset_y:i32,rounding:Rounding },
    Cover { canvas:Size,anchor:Anchor,offset_x:i32,offset_y:i32,rounding:Rounding },
    Contain { canvas:Size,anchor:Anchor,offset_x:i32,offset_y:i32,background:Background },
    Stretch { canvas:Size },
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Alignment {pub width:u32,pub height:u32}
impl Alignment {
    fn validate(&self,output:Size)->Result<()> {
        for n in [self.width,self.height] {ensure!((2..=256).contains(&n) && n.is_power_of_two(),"explicit power-of-two output alignment required");}
        ensure!(output.width.is_multiple_of(self.width) && output.height.is_multiple_of(self.height),
            "output violates selected alignment; no implicit resize");
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema:String,pub source:SourceGeometry,pub operation:Operation,pub alignment:Alignment,
    pub allow_upscale:bool,pub allow_aspect_distortion:bool,pub scaler:String,
}
impl Request {
    pub fn from_json_slice(bytes:&[u8])->Result<Self> {
        ensure!(bytes.len()<=16_384,"geometry request exceeds16KiB");
        let value:serde_json::Value=serde_json::from_slice(bytes)?;
        crate::contracts::validate(crate::contracts::Contract::MediaGeometryRequest,&value)?;
        let request:Self=serde_json::from_slice(bytes)?;
        resolve(&request)?;Ok(request)
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Payload {
    pub request:Request,pub source_display_aspect:Ratio,pub crop:Rectangle,
    pub scaled:Size,pub canvas:Size,
    /// Pixel order left,top,right,bottom; padding is opaque RGB in this profile.
    pub padding:[u32;4],pub anchor_alignment_shift:[i32;2],
    pub requested_aspect_adjustment:Option<Ratio>,pub scaling_aspect_adjustment:Ratio,
    pub ffmpeg_filter:String,pub upscaling:bool,pub declaration_origin:String,
    pub provider_invoked:bool,pub native_qualified:bool,pub source_mutation:bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {pub schema:String,pub plan_digest:EvidenceDigest,pub payload:Payload}
fn exact_fit(maximum:Size,aspect:Ratio)->Result<Size> {
    let aspect=aspect.input()?;
    let step_x=2/gcd(aspect.numerator,2);
    let step_y=2/gcd(aspect.denominator,2);
    let step=step_x/gcd(step_x,step_y)*step_y;
    let factor=(u64::from(maximum.width)/aspect.numerator).min(u64::from(maximum.height)/aspect.denominator);
    let factor=factor-factor%step;
    let size=Size{width:(aspect.numerator*factor).try_into()?,height:(aspect.denominator*factor).try_into()?};
    size.validate()?;Ok(size)
}
fn aspect_crop(source:Size,aspect:Ratio,rounding:Rounding)->Result<Size> {
    let aspect=aspect.input()?;
    if rounding==Rounding::ExactAspect {return exact_fit(source,aspect);}
    let (width,height)=if u64::from(source.width)*aspect.denominator>=u64::from(source.height)*aspect.numerator {
        ((u64::from(source.height)*aspect.numerator/aspect.denominator).try_into()?,source.height)
    } else {
        (source.width,(u64::from(source.width)*aspect.denominator/aspect.numerator).try_into()?)
    };
    let size=Size{width:width-width%2,height:height-height%2};
    size.validate()?;Ok(size)
}
fn position(available:Size,inside:Size,anchor:Anchor,offset_x:i32,offset_y:i32)->Result<([u32;2],[i32;2])> {
    ensure!(inside.width<=available.width && inside.height<=available.height
        && offset_x%2==0 && offset_y%2==0,"placement must fit with explicit even pixel offsets");
    let dx=available.width-inside.width;let dy=available.height-inside.height;
    let (x,y)=match anchor {
        Anchor::TopLeft=>(0,0),Anchor::TopCenter=>(dx/2,0),Anchor::TopRight=>(dx,0),
        Anchor::CenterLeft=>(0,dy/2),Anchor::Center=>(dx/2,dy/2),Anchor::CenterRight=>(dx,dy/2),
        Anchor::BottomLeft=>(0,dy),Anchor::BottomCenter=>(dx/2,dy),Anchor::BottomRight=>(dx,dy),
    };
    let aligned=[x-x%2,y-y%2];
    let effective=[i64::from(aligned[0])+i64::from(offset_x),i64::from(aligned[1])+i64::from(offset_y)];
    ensure!((0..=i64::from(dx)).contains(&effective[0]) && (0..=i64::from(dy)).contains(&effective[1]),
        "placement offset moves selected geometry outside source/canvas");
    Ok(([effective[0].try_into()?,effective[1].try_into()?],[-((x%2) as i32),-((y%2) as i32)]))
}
pub fn resolve(request:&Request)->Result<Plan> {
    ensure!(request.schema==REQUEST_SCHEMA && request.scaler=="lanczos","unknown geometry/scaler profile");
    request.source.validate()?;
    let source=request.source.size();
    let full=Rectangle{x:0,y:0,width:source.width,height:source.height};
    let (crop,scaled,canvas,padding,shift,aspect_adjustment,background)=match &request.operation {
        Operation::Crop{rectangle,output}=>{
            rectangle.validate(source)?;let output=output.unwrap_or(rectangle.size());output.validate()?;
            (*rectangle,output,output,[0;4],[0;2],None,None)
        }
        Operation::AspectCrop{aspect,anchor,offset_x,offset_y,rounding}=>{
            let size=aspect_crop(source,*aspect,*rounding)?;
            let (xy,shift)=position(source,size,*anchor,*offset_x,*offset_y)?;
            let adjustment=Ratio::new(u64::from(size.width)*aspect.denominator,u64::from(size.height)*aspect.numerator)?;
            (Rectangle{x:xy[0],y:xy[1],width:size.width,height:size.height},size,size,[0;4],shift,Some(adjustment),None)
        }
        Operation::Cover{canvas,anchor,offset_x,offset_y,rounding}=>{
            canvas.validate()?;
            let target=Ratio::new(u64::from(canvas.width),u64::from(canvas.height))?;
            let size=aspect_crop(source,target,*rounding)?;
            let (xy,shift)=position(source,size,*anchor,*offset_x,*offset_y)?;
            let adjustment=Ratio::new(u64::from(size.width)*target.denominator,u64::from(size.height)*target.numerator)?;
            (Rectangle{x:xy[0],y:xy[1],width:size.width,height:size.height},*canvas,*canvas,[0;4],shift,Some(adjustment),None)
        }
        Operation::Contain{canvas,anchor,offset_x,offset_y,background}=>{
            canvas.validate()?;
            let size=exact_fit(*canvas,Ratio::new(u64::from(source.width),u64::from(source.height))?)?;
            let (xy,shift)=position(*canvas,size,*anchor,*offset_x,*offset_y)?;
            (full,size,*canvas,[xy[0],xy[1],canvas.width-size.width-xy[0],canvas.height-size.height-xy[1]],shift,None,Some(*background))
        }
        Operation::Stretch{canvas}=>{
            canvas.validate()?;(full,*canvas,*canvas,[0;4],[0;2],None,None)
        }
    };
    crop.validate(source)?;request.alignment.validate(canvas)?;
    let adjustment=Ratio::new(u64::from(scaled.width)*u64::from(crop.height),u64::from(scaled.height)*u64::from(crop.width))?;
    ensure!(request.allow_aspect_distortion || adjustment==Ratio::new(1,1)?,
        "rounded/stretch geometry changes aspect; explicit aspect-distortion permission required");
    let upscaling=scaled.width>crop.width || scaled.height>crop.height;
    ensure!(request.allow_upscale || !upscaling,"explicit upscaling permission required; no recovered-detail claim");
    let mut filter=format!("crop={}:{}:{}:{},scale={}:{}:flags=lanczos",crop.width,crop.height,crop.x,crop.y,scaled.width,scaled.height);
    if let Some(rgb)=background {
        filter.push_str(&format!(",pad={}:{}:{}:{}:color=0x{:02x}{:02x}{:02x}",
            canvas.width,canvas.height,padding[0],padding[1],rgb.red,rgb.green,rgb.blue));
    }
    filter.push_str(",setsar=1");
    let payload=Payload{request:request.clone(),source_display_aspect:Ratio::new(u64::from(source.width),u64::from(source.height))?,
        crop,scaled,canvas,padding,anchor_alignment_shift:shift,requested_aspect_adjustment:aspect_adjustment,
        scaling_aspect_adjustment:adjustment,ffmpeg_filter:filter,upscaling,
        declaration_origin:"caller_declared_geometry; native_preview_must_rebind_actual_source".into(),
        provider_invoked:false,native_qualified:false,source_mutation:false};
    let plan=Plan{schema:PLAN_SCHEMA.into(),plan_digest:digest(&payload)?,payload};
    crate::contracts::validate(crate::contracts::Contract::MediaGeometryPlan,&plan)?;
    Ok(plan)
}
impl Plan {
    pub fn validate(&self)->Result<()> {
        ensure!(self==&resolve(&self.payload.request)?,"geometry plan changed");Ok(())
    }
}
#[cfg(test)]
mod tests;
