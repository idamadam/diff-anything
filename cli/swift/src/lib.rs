//! What has to be built for speed, where the program is built to be small. Generic code of another crate, such as the PNG
//! writer's, is made where it is used, and takes the settings of that place: used in the program, it is ten times slower.

/// A picture as a file.
pub fn png(width: u32, height: u32, pixels: &[u8]) -> Result<Vec<u8>, png::EncodingError> {
    let mut to = Vec::new();
    let mut out = png::Encoder::new(&mut to, width, height);
    out.set_color(png::ColorType::Rgba);
    out.set_depth(png::BitDepth::Eight);
    out.set_compression(png::Compression::Fast);
    let mut out = out.write_header()?;
    out.write_image_data(pixels)?;
    out.finish()?;
    Ok(to)
}
