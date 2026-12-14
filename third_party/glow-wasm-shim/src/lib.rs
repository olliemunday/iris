//! Wasm stand-in for the `glow` crate: just the handful of texture calls IRIS's compositor,
//! status bar and debug overlay make. The browser build has no GL context; nothing calls these.

pub const TEXTURE_2D: u32 = 0x0DE1;
pub const TEXTURE_MIN_FILTER: u32 = 0x2801;
pub const TEXTURE_MAG_FILTER: u32 = 0x2800;
pub const NEAREST: u32 = 0x2600;
pub const RGBA: u32 = 0x1908;
pub const UNSIGNED_BYTE: u32 = 0x1401;
pub const UNPACK_ROW_LENGTH: u32 = 0x0CF2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Texture(pub u32);

pub struct Context;

pub enum PixelUnpackData<'a> {
    Slice(Option<&'a [u8]>),
}

pub trait HasContext {
    unsafe fn create_texture(&self) -> Result<Texture, String>;
    unsafe fn delete_texture(&self, tex: Texture);
    unsafe fn bind_texture(&self, target: u32, tex: Option<Texture>);
    unsafe fn tex_parameter_i32(&self, target: u32, name: u32, value: i32);
    unsafe fn pixel_store_i32(&self, name: u32, value: i32);
    #[allow(clippy::too_many_arguments)]
    unsafe fn tex_image_2d(&self, target: u32, level: i32, internal: i32, w: i32, h: i32, border: i32, format: u32, ty: u32, data: PixelUnpackData<'_>);
    #[allow(clippy::too_many_arguments)]
    unsafe fn tex_sub_image_2d(&self, target: u32, level: i32, x: i32, y: i32, w: i32, h: i32, format: u32, ty: u32, data: PixelUnpackData<'_>);
}

impl HasContext for Context {
    unsafe fn create_texture(&self) -> Result<Texture, String> { Err("no GL in the wasm build".into()) }
    unsafe fn delete_texture(&self, _: Texture) {}
    unsafe fn bind_texture(&self, _: u32, _: Option<Texture>) {}
    unsafe fn tex_parameter_i32(&self, _: u32, _: u32, _: i32) {}
    unsafe fn pixel_store_i32(&self, _: u32, _: i32) {}
    unsafe fn tex_image_2d(&self, _: u32, _: i32, _: i32, _: i32, _: i32, _: i32, _: u32, _: u32, _: PixelUnpackData<'_>) {}
    unsafe fn tex_sub_image_2d(&self, _: u32, _: i32, _: i32, _: i32, _: i32, _: i32, _: u32, _: u32, _: PixelUnpackData<'_>) {}
}
