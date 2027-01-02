use iced::advanced::mouse;
use iced::wgpu;
use iced::widget::{Space, Widget, column, container, shader, stack};
use iced::{Color, Element, Length, Padding, Rectangle};

/// Default height of the bottom fade scrim over scrollable views.
pub const SCROLL_BOTTOM_FADE_HEIGHT: f32 = 16.0;

/// Width of iced's default vertical scrollbar, excluded from fade scrims so the
/// gradient/feather never paints over the scrollbar rail or thumb.
pub const SCROLLBAR_WIDTH: f32 = 10.0;

const SHADER_SOURCE: &str = r#"
struct Uniforms {
    color: vec4<f32>,
    from_top: f32,
    _pad0: f32,
    _pad1: f32,
    _pad2: f32,
};

@group(0) @binding(0)
var<uniform> u: Uniforms;

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> VertexOut {
    var pos = array<vec2<f32>, 4>(
        vec2<f32>(-1.0,  1.0),
        vec2<f32>( 1.0,  1.0),
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 1.0, -1.0),
    );
    var uvs = array<vec2<f32>, 4>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 1.0),
    );

    var out: VertexOut;
    out.clip_pos = vec4<f32>(pos[idx], 0.0, 1.0);
    out.uv = uvs[idx];
    return out;
}

// Interleaved Gradient Noise (Jimenez 2014): low-discrepancy spatial dither
// that eliminates 8-bit quantization banding with no visible tiling pattern.
fn ign(pos: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(pos, vec2<f32>(0.06711056, 0.00583715))));
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let t = clamp(select(1.0 - in.uv.y, in.uv.y, u.from_top > 0.5), 0.0, 1.0);

    // Continuous C1-smooth falloff: solid behind the search bar, gently eased
    // behind secondary controls, and zero slope kink into transparency.
    let alpha_base = 1.0 - smoothstep(0.0, 1.0, pow(t, 2.2));

    // Centered ±1/255 dither breaks dark-theme quantization stripes before the
    // 8-bit swapchain write.
    let noise = (ign(in.clip_pos.xy) - 0.5) / 255.0;
    let a = clamp(u.color.a * alpha_base + noise, 0.0, 1.0);

    return vec4<f32>(u.color.rgb * a, a);
}
"#;

const UNIFORM_SIZE: u64 = 32;

fn encode_uniforms(color: Color, from_top: bool) -> [u8; 32] {
    let linear = color.into_linear();
    let flag: f32 = if from_top { 1.0 } else { 0.0 };
    let mut bytes = [0u8; 32];
    for (i, v) in linear.iter().enumerate() {
        bytes[i * 4..(i + 1) * 4].copy_from_slice(&v.to_ne_bytes());
    }
    bytes[16..20].copy_from_slice(&flag.to_ne_bytes());
    bytes
}

pub struct DitheredFadePipeline {
    pipeline: wgpu::RenderPipeline,
    uniform_top: wgpu::Buffer,
    uniform_bottom: wgpu::Buffer,
    bind_group_top: wgpu::BindGroup,
    bind_group_bottom: wgpu::BindGroup,
}

impl shader::Pipeline for DitheredFadePipeline {
    fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("cadence.fade_shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER_SOURCE.into()),
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cadence.fade_shader.bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let make_uniform_buffer = |label| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: UNIFORM_SIZE,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };

        let uniform_top = make_uniform_buffer("cadence.fade_shader.uniform.top");
        let uniform_bottom = make_uniform_buffer("cadence.fade_shader.uniform.bottom");

        let make_bind_group = |label, buffer: &wgpu::Buffer| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(label),
                layout: &bind_group_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            })
        };

        let bind_group_top = make_bind_group("cadence.fade_shader.bg.top", &uniform_top);
        let bind_group_bottom = make_bind_group("cadence.fade_shader.bg.bottom", &uniform_bottom);

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cadence.fade_shader.layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("cadence.fade_shader.pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        });

        Self {
            pipeline,
            uniform_top,
            uniform_bottom,
            bind_group_top,
            bind_group_bottom,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DitheredFadePrimitive {
    pub color: Color,
    pub from_top: bool,
}

impl shader::Primitive for DitheredFadePrimitive {
    type Pipeline = DitheredFadePipeline;

    fn prepare(
        &self,
        pipeline: &mut Self::Pipeline,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        _bounds: &Rectangle,
        _viewport: &shader::Viewport,
    ) {
        let bytes = encode_uniforms(self.color, self.from_top);
        let buffer = if self.from_top {
            &pipeline.uniform_top
        } else {
            &pipeline.uniform_bottom
        };
        queue.write_buffer(buffer, 0, &bytes);
    }

    fn draw(&self, pipeline: &Self::Pipeline, render_pass: &mut wgpu::RenderPass<'_>) -> bool {
        let bind_group = if self.from_top {
            &pipeline.bind_group_top
        } else {
            &pipeline.bind_group_bottom
        };
        render_pass.set_pipeline(&pipeline.pipeline);
        render_pass.set_bind_group(0, bind_group, &[]);
        render_pass.draw(0..4, 0..1);
        true
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DitheredFade {
    color: Color,
    from_top: bool,
}

impl<M> shader::Program<M> for DitheredFade {
    type State = ();
    type Primitive = DitheredFadePrimitive;

    fn draw(
        &self,
        _state: &Self::State,
        _cursor: mouse::Cursor,
        _bounds: Rectangle,
    ) -> Self::Primitive {
        DitheredFadePrimitive {
            color: self.color,
            from_top: self.from_top,
        }
    }
}

/// Renders a smooth, IGN-dithered gradient fade overlay using a WGSL shader.
pub fn dithered_fade<'a, M: 'a>(bg: Color, height: Length, from_top: bool) -> Element<'a, M> {
    shader(DitheredFade {
        color: bg,
        from_top,
    })
    .width(Length::Fill)
    .height(height)
    .boxed()
}

/// Thin shader-dithered linear gradient overlay fading between `bg` and
/// transparent to soften the clipped edge where scrollable content disappears
/// under a fixed header or above a footer bar.
pub fn scroll_edge_fade<'a, M: 'a>(bg: Color, height: f32, from_top: bool) -> Element<'a, M> {
    dithered_fade(bg, Length::Fixed(height), from_top)
}

/// Layers a floating `header` over a scrollable `content` element with a
/// continuous IGN-dithered WGSL gradient spanning from the very top edge (`bg`
/// opaque) down for `top_fade_height` logical pixels, plus a soft bottom fade.
/// Both scrims stop before the vertical scrollbar (`SCROLLBAR_WIDTH`).
pub fn with_floating_header_fade<'a, M: 'a>(
    content: Element<'a, M>,
    header: Element<'a, M>,
    bg: Color,
    header_padding: Padding,
    top_fade_height: f32,
) -> Element<'a, M> {
    let scrims = container(
        column![
            dithered_fade(bg, Length::Fixed(top_fade_height), true),
            Space::new().height(Length::Fill),
            scroll_edge_fade(bg, SCROLL_BOTTOM_FADE_HEIGHT, false),
        ]
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(Padding {
        right: SCROLLBAR_WIDTH,
        ..Default::default()
    });

    let header_layer = container(header)
        .width(Length::Fill)
        .padding(header_padding);

    stack![content, scrims, header_layer]
        .width(Length::Fill)
        .height(Length::Fill)
        .boxed()
}
