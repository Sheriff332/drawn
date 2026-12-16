use crate::*;

#[derive(Clone, Default)]
pub struct Rect {
    pub(crate) properties: Properties,
    pub(crate) pos: Option<Point>,
    pub(crate) width: Option<f32>,
    pub(crate) height: Option<f32>,
    pub(crate) rx: Option<f32>,
    pub(crate) ry: Option<f32>,
}

impl Rect {
    pub fn at(mut self, x: f32, y: f32) -> Self {
        self.pos = Some(Point::from(x, y));
        self
    }
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = Some(width);
        self.height = Some(height);
        self
    }
    pub fn round(mut self, rx: f32, ry: f32) -> Self {
        self.rx = Some(rx);
        self.ry = Some(ry);
        self
    }
}
impl Element for Rect {
    fn expand(&mut self) -> ExpandElement {
        let mut expr = r#"<rect"#.to_string();
        if let Some(pos) = self.pos {
            write!(&mut expr, r#" x="{}" y="{}""#, pos.x, pos.y).unwrap();
        }
        if let Some(rx) = self.rx {
            write!(&mut expr, r#" rx="{}""#, rx).unwrap();
        }
        if let Some(ry) = self.ry {
            write!(&mut expr, r#" ry="{}""#, ry).unwrap();
        }
        if let Some(width) = self.width {
            write!(&mut expr, r#" width="{}""#, width).unwrap();
        }
        if let Some(height) = self.height {
            write!(&mut expr, r#" height="{}""#, height).unwrap();
        }
        self.properties.to_raw_svg(&mut expr, StyleTarget::All);
        expr += r#" />"#;
        ExpandElement::RawSvg(expr)
    }
}

impl_properties!(Rect);
