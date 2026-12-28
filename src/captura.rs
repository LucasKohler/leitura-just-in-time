use std::collections::HashMap;
use std::fs;
use std::path::Path;

use egui::epaint::{Mesh, Primitive};
use egui::{Context, RawInput, Rect, TextureId};

pub const LARGURA_PADRAO: u32 = 1440;
pub const ALTURA_PADRAO: u32 = 900;

struct Textura {
    largura: usize,
    altura: usize,
    pixels: Vec<u8>,
    options: egui::TextureOptions,
}

fn filtro_nearest(options: egui::TextureOptions) -> bool {
    options.magnification == egui::TextureOptions::NEAREST.magnification
        || options.minification == egui::TextureOptions::NEAREST.minification
}

fn converter_imagem(imagem: &egui::ImageData) -> (usize, usize, Vec<u8>) {
    match imagem {
        egui::ImageData::Color(color_image) => {
            let [largura, altura] = color_image.size;
            let mut pixels = Vec::with_capacity(largura * altura * 4);
            for pixel in &color_image.pixels {
                pixels.extend_from_slice(&pixel.to_array());
            }
            (largura, altura, pixels)
        }
        egui::ImageData::Font(font_image) => {
            let [largura, altura] = font_image.size;
            let mut pixels = Vec::with_capacity(largura * altura * 4);
            for cobertura in &font_image.pixels {
                let valor = (cobertura.clamp(0.0, 1.0) * 255.0).round() as u8;
                pixels.extend_from_slice(&[valor, valor, valor, valor]);
            }
            (largura, altura, pixels)
        }
    }
}

fn aplicar_delta(
    texturas: &mut HashMap<TextureId, Textura>,
    delta: &egui::TexturesDelta,
) {
    for (id, imagem_delta) in &delta.set {
        let (largura, altura, pixels) = converter_imagem(&imagem_delta.image);
        if let Some([offset_x, offset_y]) = imagem_delta.pos {
            if let Some(textura) = texturas.get_mut(id) {
                if largura <= textura.largura && altura <= textura.altura {
                    for y in 0..altura {
                        let destino_y = offset_y + y;
                        if destino_y >= textura.altura {
                            break;
                        }
                        for x in 0..largura {
                            let destino_x = offset_x + x;
                            if destino_x >= textura.largura {
                                break;
                            }
                            let origem = (y * largura + x) * 4;
                            let destino =
                                (destino_y * textura.largura + destino_x) * 4;
                            textura.pixels[destino..destino + 4]
                                .copy_from_slice(&pixels[origem..origem + 4]);
                        }
                    }
                    textura.options = imagem_delta.options;
                    continue;
                }
            }
        }
        texturas.insert(
            *id,
            Textura {
                largura,
                altura,
                pixels,
                options: imagem_delta.options,
            },
        );
    }
}

fn cor_premult(cor: egui::Color32) -> [f32; 4] {
    let [r, g, b, a] = cor.to_array();
    [
        r as f32 / 255.0,
        g as f32 / 255.0,
        b as f32 / 255.0,
        a as f32 / 255.0,
    ]
}

fn texel(textura: &Textura, ix: usize, iy: usize) -> [f32; 4] {
    let indice = (iy * textura.largura + ix) * 4;
    [
        textura.pixels[indice] as f32 / 255.0,
        textura.pixels[indice + 1] as f32 / 255.0,
        textura.pixels[indice + 2] as f32 / 255.0,
        textura.pixels[indice + 3] as f32 / 255.0,
    ]
}

fn amostrar_textura(textura: &Textura, u: f32, v: f32) -> [f32; 4] {
    if textura.largura == 0 || textura.altura == 0 {
        return [1.0, 1.0, 1.0, 1.0];
    }
    let u = u.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);
    if filtro_nearest(textura.options) {
        let ix = ((u * textura.largura as f32).floor() as usize)
            .min(textura.largura - 1);
        let iy = ((v * textura.altura as f32).floor() as usize)
            .min(textura.altura - 1);
        return texel(textura, ix, iy);
    }
    let largura = textura.largura as f32;
    let altura = textura.altura as f32;
    let x = u * largura - 0.5;
    let y = v * altura - 0.5;
    let x0 = x.floor();
    let y0 = y.floor();
    let fx = x - x0;
    let fy = y - y0;

    let max_x = textura.largura as i32 - 1;
    let max_y = textura.altura as i32 - 1;
    let ix0 = (x0 as i32).clamp(0, max_x) as usize;
    let ix1 = (x0 as i32 + 1).clamp(0, max_x) as usize;
    let iy0 = (y0 as i32).clamp(0, max_y) as usize;
    let iy1 = (y0 as i32 + 1).clamp(0, max_y) as usize;

    let c00 = texel(textura, ix0, iy0);
    let c10 = texel(textura, ix1, iy0);
    let c01 = texel(textura, ix0, iy1);
    let c11 = texel(textura, ix1, iy1);

    let mut resultado = [0.0f32; 4];
    for canal in 0..4 {
        let topo = c00[canal] * (1.0 - fx) + c10[canal] * fx;
        let base = c01[canal] * (1.0 - fx) + c11[canal] * fx;
        resultado[canal] = topo * (1.0 - fy) + base * fy;
    }
    resultado
}

#[allow(clippy::too_many_arguments)]
fn renderizar_mesh(
    mesh: &Mesh,
    clip_rect: Rect,
    escala: f32,
    largura: usize,
    altura: usize,
    pixels: &mut [u8],
    texturas: &HashMap<TextureId, Textura>,
) {
    if mesh.indices.is_empty() || mesh.vertices.is_empty() {
        return;
    }

    let clip_min_x = (clip_rect.min.x * escala).max(0.0).min(largura as f32);
    let clip_min_y = (clip_rect.min.y * escala).max(0.0).min(altura as f32);
    let clip_max_x = (clip_rect.max.x * escala).max(0.0).min(largura as f32);
    let clip_max_y = (clip_rect.max.y * escala).max(0.0).min(altura as f32);
    if clip_max_x <= clip_min_x || clip_max_y <= clip_min_y {
        return;
    }

    let clip_x0 = clip_min_x.floor() as i32;
    let clip_y0 = clip_min_y.floor() as i32;
    let clip_x1 = clip_max_x.ceil() as i32;
    let clip_y1 = clip_max_y.ceil() as i32;

    let textura = texturas.get(&mesh.texture_id);

    for triangulo in mesh.indices.chunks_exact(3) {
        let (Some(v0), Some(v1), Some(v2)) = (
            mesh.vertices.get(triangulo[0] as usize),
            mesh.vertices.get(triangulo[1] as usize),
            mesh.vertices.get(triangulo[2] as usize),
        ) else {
            continue;
        };

        let p0 = [v0.pos.x * escala, v0.pos.y * escala];
        let mut p1 = [v1.pos.x * escala, v1.pos.y * escala];
        let mut p2 = [v2.pos.x * escala, v2.pos.y * escala];

        let mut area = (p1[0] - p0[0]) * (p2[1] - p0[1])
            - (p2[0] - p0[0]) * (p1[1] - p0[1]);
        if area.abs() < 1e-6 {
            continue;
        }

        let mut c1 = cor_premult(v1.color);
        let mut c2 = cor_premult(v2.color);
        let mut uv1 = [v1.uv.x, v1.uv.y];
        let mut uv2 = [v2.uv.x, v2.uv.y];
        if area < 0.0 {
            std::mem::swap(&mut p1, &mut p2);
            std::mem::swap(&mut c1, &mut c2);
            std::mem::swap(&mut uv1, &mut uv2);
            area = -area;
        }
        let inversa_area = 1.0 / area;

        let min_x = p0[0].min(p1[0]).min(p2[0]).floor() as i32;
        let max_x = p0[0].max(p1[0]).max(p2[0]).ceil() as i32;
        let min_y = p0[1].min(p1[1]).min(p2[1]).floor() as i32;
        let max_y = p0[1].max(p1[1]).max(p2[1]).ceil() as i32;

        let x0 = min_x.max(clip_x0).max(0);
        let x1 = max_x.min(clip_x1).min(largura as i32);
        let y0 = min_y.max(clip_y0).max(0);
        let y1 = max_y.min(clip_y1).min(altura as i32);
        if x0 >= x1 || y0 >= y1 {
            continue;
        }

        let c0 = cor_premult(v0.color);
        let uv0 = [v0.uv.x, v0.uv.y];

        for y in y0..y1 {
            let py = y as f32 + 0.5;
            if py < clip_min_y || py >= clip_max_y {
                continue;
            }
            for x in x0..x1 {
                let px = x as f32 + 0.5;
                if px < clip_min_x || px >= clip_max_x {
                    continue;
                }

                let e0 = (p2[0] - p1[0]) * (py - p1[1])
                    - (p2[1] - p1[1]) * (px - p1[0]);
                let e1 = (p0[0] - p2[0]) * (py - p2[1])
                    - (p0[1] - p2[1]) * (px - p2[0]);
                let e2 = (p1[0] - p0[0]) * (py - p0[1])
                    - (p1[1] - p0[1]) * (px - p0[0]);
                let top_left = |a: [f32; 2], b: [f32; 2]| -> bool {
                    b[1] < a[1] || (b[1] == a[1] && b[0] > a[0])
                };
                let cobre = |e: f32, a: [f32; 2], b: [f32; 2]| -> bool {
                    if e > 1e-4 {
                        true
                    } else if e < -1e-4 {
                        false
                    } else {
                        top_left(a, b)
                    }
                };
                if !cobre(e0, p1, p2) || !cobre(e1, p2, p0) || !cobre(e2, p0, p1)
                {
                    continue;
                }

                let w0 = e0 * inversa_area;
                let w1 = e1 * inversa_area;
                let w2 = e2 * inversa_area;

                let u = uv0[0] * w0 + uv1[0] * w1 + uv2[0] * w2;
                let v = uv0[1] * w0 + uv1[1] * w1 + uv2[1] * w2;
                let cor_textura = match textura {
                    Some(textura) => amostrar_textura(textura, u, v),
                    None => [1.0, 1.0, 1.0, 1.0],
                };

                let mut origem = [0.0f32; 4];
                for canal in 0..4 {
                    let cor_vertice =
                        c0[canal] * w0 + c1[canal] * w1 + c2[canal] * w2;
                    origem[canal] =
                        (cor_vertice * cor_textura[canal]).clamp(0.0, 1.0);
                }
                if origem[3] <= 0.0 && origem[0] <= 0.0 && origem[1] <= 0.0 && origem[2] <= 0.0 {
                    continue;
                }

                let indice = ((y as usize) * largura + x as usize) * 4;
                let inv_alpha = 1.0 - origem[3];
                for canal in 0..4 {
                    let destino = pixels[indice + canal] as f32 / 255.0;
                    let resultado =
                        (origem[canal] + destino * inv_alpha).clamp(0.0, 1.0);
                    pixels[indice + canal] = (resultado * 255.0).round() as u8;
                }
            }
        }
    }
}

fn salvar_png(
    caminho: &Path,
    largura: u32,
    altura: u32,
    premultiplicado: &[u8],
) -> Result<(), String> {
    let mut rgba = vec![0u8; premultiplicado.len()];
    for i in (0..premultiplicado.len()).step_by(4) {
        let alpha = premultiplicado[i + 3];
        if alpha == 255 {
            rgba[i..i + 4].copy_from_slice(&premultiplicado[i..i + 4]);
        } else if alpha == 0 {
            rgba[i] = 0;
            rgba[i + 1] = 0;
            rgba[i + 2] = 0;
            rgba[i + 3] = 0;
        } else {
            let fator = 255.0 / alpha as f32;
            rgba[i] = (premultiplicado[i] as f32 * fator)
                .round()
                .clamp(0.0, 255.0) as u8;
            rgba[i + 1] = (premultiplicado[i + 1] as f32 * fator)
                .round()
                .clamp(0.0, 255.0) as u8;
            rgba[i + 2] = (premultiplicado[i + 2] as f32 * fator)
                .round()
                .clamp(0.0, 255.0) as u8;
            rgba[i + 3] = alpha;
        }
    }

    if let Some(pai) = caminho.parent() {
        if !pai.as_os_str().is_empty() {
            fs::create_dir_all(pai).map_err(|erro| {
                format!("não consegui criar o diretório {}: {erro}", pai.display())
            })?;
        }
    }

    let imagem = image::RgbaImage::from_raw(largura, altura, rgba)
        .ok_or_else(|| "tamanho de buffer inválido para a imagem".to_string())?;
    imagem.save(caminho).map_err(|erro| {
        format!("não consegui salvar {}: {erro}", caminho.display())
    })?;
    Ok(())
}

pub fn capturar_para_png(
    caminho: impl AsRef<Path>,
    largura: u32,
    altura: u32,
    mut ui: impl FnMut(&egui::Context),
) -> Result<(), String> {
    if largura == 0 || altura == 0 {
        return Err("largura e altura precisam ser positivas".to_string());
    }

    let ctx = Context::default();
    ctx.set_pixels_per_point(1.0);

    let mut raw_input = RawInput {
        screen_rect: Some(Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::Vec2::new(largura as f32, altura as f32),
        )),
        ..Default::default()
    };

    let mut texturas: HashMap<TextureId, Textura> = HashMap::new();

    let saida1 = ctx.run(raw_input.clone(), |ctx| ui(ctx));
    aplicar_delta(&mut texturas, &saida1.textures_delta);

    raw_input.time = Some(0.1);
    let saida2 = ctx.run(raw_input, |ctx| ui(ctx));
    aplicar_delta(&mut texturas, &saida2.textures_delta);

    let escala = saida2.pixels_per_point;
    let primitivas = ctx.tessellate(saida2.shapes, escala);

    let mut pixels = vec![0u8; largura as usize * altura as usize * 4];
    for primitiva in primitivas {
        if let Primitive::Mesh(mesh) = primitiva.primitive {
            renderizar_mesh(
                &mesh,
                primitiva.clip_rect,
                escala,
                largura as usize,
                altura as usize,
                &mut pixels,
                &texturas,
            );
        }
    }

    salvar_png(caminho.as_ref(), largura, altura, &pixels)
}

pub fn capturar_1440x900(
    caminho: impl AsRef<Path>,
    ui: impl FnMut(&egui::Context),
) -> Result<(), String> {
    capturar_para_png(caminho, LARGURA_PADRAO, ALTURA_PADRAO, ui)
}
