use super::*;

#[cfg(test)]
pub(super) type Frame = [[Option<[u8; 4]>; FRAME_W as usize]; FRAME_H as usize];

pub(super) type SizedFrame = Vec<Vec<Option<[u8; 4]>>>;

pub(super) fn slice_frame_at(
    data: &[u8],
    w: u32,
    h: u32,
    fw: u32,
    fh: u32,
    col: u32,
    row: u32,
    flip: bool,
) -> SizedFrame {
    let mut out = vec![vec![None; fw as usize]; fh as usize];
    for fy in 0..fh {
        for fx in 0..fw {
            let sx = (col * fw + fx) as usize;
            let sy = (row * fh + fy) as usize;
            if sx >= w as usize || sy >= h as usize {
                continue;
            }
            let i = (sy * w as usize + sx) * 4;
            let alpha = data.get(i + 3).copied().unwrap_or(0);
            if alpha == 0 {
                continue;
            }
            let px = [
                data[i],
                data[i + 1],
                data[i + 2],
                alpha,
            ];
            let out_x = if flip {
                (fw - 1 - fx) as usize
            } else {
                fx as usize
            };
            out[fy as usize][out_x] = Some(px);
        }
    }
    out
}

pub(super) fn frame_to_image_at(f: &SizedFrame, fw: u32, fh: u32) -> Image {
    let mut pixels = vec![0u8; (fw * fh * 4) as usize];
    for y in 0..fh as usize {
        for x in 0..fw as usize {
            if let Some(col) = f[y][x] {
                let i = (y * fw as usize + x) * 4;
                pixels[i..i + 4].copy_from_slice(&col);
            }
        }
    }
    Image::new(
        bevy::render::render_resource::Extent3d {
            width: fw,
            height: fh,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        pixels,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::default(),
    )
}

#[cfg(test)]
pub(super) fn slice_frame(data: &[u8], w: u32, h: u32, col: u32, row: u32, flip: bool) -> Frame {
    slice_frame_at(data, w, h, FRAME_W, FRAME_H, col, row, flip)
        .iter()
        .map(|row| row.clone().try_into().expect("frame width stays 32"))
        .collect::<Vec<_>>()
        .try_into()
        .expect("frame height stays 32")
}

pub(super) fn build_action_frames(
    images: &mut Assets<Image>,
    data: &[u8],
    w: u32,
    h: u32,
    cols: u32,
) -> Vec<Handle<Image>> {
    build_action_frames_at(images, data, w, h, FRAME_W, FRAME_H, cols)
}

pub(super) fn build_action_frames_at(
    images: &mut Assets<Image>,
    data: &[u8],
    w: u32,
    h: u32,
    fw: u32,
    fh: u32,
    cols: u32,
) -> Vec<Handle<Image>> {
    let mut out = Vec::with_capacity(DIRECTIONS * cols as usize);
    for (row, flip) in DIR_SELECT {
        for col in 0..cols {
            let frame = slice_frame_at(data, w, h, fw, fh, col, row, flip);
            out.push(images.add(frame_to_image_at(&frame, fw, fh)));
        }
    }
    out
}

pub(super) fn build_horse_idle_frames(
    images: &mut Assets<Image>,
    data: &[u8],
    w: u32,
    h: u32,
) -> Vec<Handle<Image>> {
    let group = |row: u32| match row {
        ROW_DOWN => 0u32,
        ROW_UP => 2u32,
        _ => 4u32,
    };
    let mut out = Vec::with_capacity(DIRECTIONS * HORSE_IDLE_FRAMES);
    for (row, flip) in DIR_SELECT {
        let base = group(row);
        for f in 0..HORSE_IDLE_FRAMES as u32 {
            let frame = slice_frame_at(
                data,
                w,
                h,
                HORSE_FRAME_W,
                HORSE_FRAME_H,
                base + f,
                0,
                flip,
            );
            out.push(images.add(frame_to_image_at(&frame, HORSE_FRAME_W, HORSE_FRAME_H)));
        }
    }
    out
}

pub(super) fn build_horse_run_frames(
    images: &mut Assets<Image>,
    data: &[u8],
    w: u32,
    h: u32,
) -> Vec<Handle<Image>> {
    build_action_frames_at(
        images,
        data,
        w,
        h,
        HORSE_FRAME_W,
        HORSE_FRAME_H,
        HORSE_RUN_FRAMES as u32,
    )
}
