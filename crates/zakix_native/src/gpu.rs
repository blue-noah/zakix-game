//! La GPU: riceve dei triangoli colorati, e li mostra. Nient'altro: questo file non si prova senza una
//! scheda grafica (docs/architettura.md, punto 5).

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

use zakix_scene::{Color, List};

use crate::mesh::{Mesh, VERTEX};

const SHADER: &str = "
struct Corner { @builtin(position) at: vec4f, @location(0) color: vec4f }
@vertex fn corner(@location(0) at: vec2f, @location(1) color: vec4f) -> Corner {
    return Corner(vec4f(at, 0.0, 1.0), color);
}
@fragment fn paint(corner: Corner) -> @location(0) vec4f { return corner.color; }
";
/// I campioni per punto: i bordi netti, ma non a scalini.
const SAMPLES: u32 = 4;

/// Che cosa non va.
pub type Error = Box<dyn std::error::Error>;

struct Unpark(Thread);

impl Wake for Unpark {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

/// Aspetta un futuro fermando il filo: wgpu chiede così la scheda.
fn wait<F: Future>(future: F) -> F::Output {
    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let mut context = Context::from_waker(&waker);
    let mut future = pin!(future);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => return output,
            Poll::Pending => thread::park(),
        }
    }
}

#[derive(Debug)]
struct Painter {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    format: wgpu::TextureFormat,
    smooth: wgpu::Texture,
    vertices: wgpu::Buffer,
    mesh: Mesh,
}

fn vertices(device: &wgpu::Device, size: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("triangoli"),
        size: size as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl Painter {
    fn new(adapter: &wgpu::Adapter, format: wgpu::TextureFormat) -> Result<Self, Error> {
        let (device, queue) = wait(adapter.request_device(&wgpu::DeviceDescriptor {
            required_limits: wgpu::Limits::default().using_resolution(adapter.limits()),
            ..Default::default()
        }))?;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: None,
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: VERTEX as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Unorm8x4],
                })],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState { count: SAMPLES, ..Default::default() },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: None,
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(format.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        let smooth = smooth(&device, format, 1, 1);
        let vertices = vertices(&device, 1 << 16);
        Ok(Self { device, queue, pipeline, format, smooth, vertices, mesh: Mesh::default() })
    }

    fn paint(&mut self, list: &List, target: &wgpu::Texture, scale: f64) {
        let (width, height) = (target.width(), target.height());
        if (self.smooth.width(), self.smooth.height()) != (width, height) {
            self.smooth = smooth(&self.device, self.format, width, height);
        }
        #[expect(clippy::cast_possible_truncation, reason = "una scala è un numero piccolo")]
        self.mesh.fill(list, (width, height), (scale / 16.0) as f32);
        if self.vertices.size() < self.mesh.bytes.len() as u64 {
            self.vertices = vertices(&self.device, self.mesh.bytes.len().next_power_of_two());
        }
        self.queue.write_buffer(&self.vertices, 0, &self.mesh.bytes);

        let [red, green, blue] = list.palette.rgb(Color::Ground).map(|channel| f64::from(channel) / 255.0);
        let view = |texture: &wgpu::Texture| texture.create_view(&wgpu::TextureViewDescriptor::default());
        let (smooth, target) = (view(&self.smooth), view(target));
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &smooth,
                depth_slice: None,
                resolve_target: Some(&target),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color { r: red, g: green, b: blue, a: 1.0 }),
                    store: wgpu::StoreOp::Discard,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.draw(0..self.mesh.vertices(), 0..1);
        drop(pass);
        self.queue.submit([encoder.finish()]);
    }
}

fn texture(
    format: wgpu::TextureFormat,
    width: u32,
    height: u32,
    samples: u32,
) -> wgpu::TextureDescriptor<'static> {
    wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: samples,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    }
}

fn smooth(device: &wgpu::Device, format: wgpu::TextureFormat, width: u32, height: u32) -> wgpu::Texture {
    device.create_texture(&texture(format, width, height, SAMPLES))
}

/// Il disegnatore di una finestra.
#[derive(Debug)]
pub struct Gpu {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    painter: Painter,
}

impl Gpu {
    /// Prepara una finestra di `width` × `height` punti veri.
    ///
    /// # Errors
    ///
    /// Non c'è una scheda grafica che la sappia disegnare.
    pub fn new(
        target: impl Into<wgpu::SurfaceTarget<'static>>,
        width: u32,
        height: u32,
    ) -> Result<Self, Error> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance.create_surface(target)?;
        let adapter = wait(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: Some(&surface),
            ..Default::default()
        }))?;
        let mut config = surface
            .get_default_config(&adapter, width.max(1), height.max(1))
            .ok_or("la finestra non si può disegnare")?;
        // I colori della tavolozza sono già per lo schermo: serve un formato che non li converta.
        let formats = surface.get_capabilities(&adapter).formats;
        if let Some(plain) = formats.iter().find(|format| format.remove_srgb_suffix() == **format) {
            config.format = *plain;
        }
        config.view_formats = vec![config.format];
        config.present_mode = wgpu::PresentMode::AutoVsync;
        let painter = Painter::new(&adapter, config.format)?;
        surface.configure(&painter.device, &config);
        Ok(Self { surface, config, painter })
    }

    /// La finestra ha cambiato misura.
    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            (self.config.width, self.config.height) = (width, height);
            self.surface.configure(&self.painter.device, &self.config);
        }
    }

    /// Mostra un quadro, dove un punto della scena ne fa `scale` veri.
    pub fn draw(&mut self, list: &List, scale: f64) {
        match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => {
                self.painter.paint(list, &frame.texture, scale);
                self.painter.queue.present(frame);
            }
            wgpu::CurrentSurfaceTexture::Suboptimal(_)
            | wgpu::CurrentSurfaceTexture::Outdated
            | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.painter.device, &self.config);
            }
            _ => {}
        }
    }
}

/// Un quadro in un'immagine, senza finestra: i punti in RGBA, riga per riga.
///
/// # Errors
///
/// Non c'è una scheda grafica, o non restituisce l'immagine.
pub fn picture(list: &List, width: u32, height: u32, scale: f64) -> Result<Vec<u8>, Error> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = wait(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))?;
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut painter = Painter::new(&adapter, format)?;
    let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC;
    let target = painter
        .device
        .create_texture(&wgpu::TextureDescriptor { usage, ..texture(format, width, height, 1) });
    painter.paint(list, &target, scale);

    let row = (4 * width).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let back = painter.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(row * height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = painter.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None };
    encoder.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo { buffer: &back, layout },
        target.size(),
    );
    painter.queue.submit([encoder.finish()]);
    back.map_async(wgpu::MapMode::Read, .., |_| {});
    painter.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None })?;
    let mapped = back.get_mapped_range(..)?;
    Ok(mapped.chunks(row as usize).flat_map(|line| &line[..4 * width as usize]).copied().collect())
}
