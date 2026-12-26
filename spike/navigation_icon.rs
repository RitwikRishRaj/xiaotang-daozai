//! 独立功能插件在设置侧栏与岛上快捷导航共用的静态矢量图标。
use crate::plugin_canvas::{parse_path, PathCommand};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
#[serde(try_from = "NavigationIconSpec")]
pub(crate) struct NavigationIcon {
    path: String,
    background: String,
    #[serde(skip)]
    commands: Vec<PathCommand>,
    #[serde(skip)]
    background_rgb: [u8; 3],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NavigationIconSpec {
    path: String,
    background: String,
}

impl TryFrom<NavigationIconSpec> for NavigationIcon {
    type Error = &'static str;

    fn try_from(spec: NavigationIconSpec) -> Result<Self, Self::Error> {
        let NavigationIconSpec { path, background } = spec;
        let hex = background
            .strip_prefix('#')
            .filter(|hex| hex.len() == 6 && hex.bytes().all(|byte| byte.is_ascii_hexdigit()))
            .ok_or(crate::tr!("navigationIcon.background 须为 #RRGGBB", "navigationIcon.background must be #RRGGBB"))?;
        let [_, red, green, blue] = u32::from_str_radix(hex, 16)
            .map_err(|_| crate::tr!("navigationIcon.background 须为 #RRGGBB", "navigationIcon.background must be #RRGGBB"))?
            .to_be_bytes();
        if path.len() > 1024 || !path.is_ascii() {
            return Err(crate::tr!("navigationIcon.path 最多 1024 个 ASCII 字节", "navigationIcon.path is limited to 1024 ASCII bytes"));
        }
        let commands = parse_path(&path, 64)
            .map_err(|_| crate::tr!("navigationIcon.path 只支持 M、L、H、V、Q、C、Z，最多 64 条命令", "navigationIcon.path only supports M, L, H, V, Q, C and Z, up to 64 commands"))?;
        let mut draws = false;
        let inside = |point: &[f32; 2]| point.iter().all(|value| (0.0..=24.0).contains(value));
        for command in &commands {
            let valid = match command {
                PathCommand::Move(to) => inside(to),
                PathCommand::Line(to) => inside(to),
                PathCommand::Quad(control, to) => inside(control) && inside(to),
                PathCommand::Cubic(first, second, to) => inside(first) && inside(second) && inside(to),
                PathCommand::Close => true,
            };
            if !valid {
                return Err(crate::tr!("navigationIcon.path 坐标须在 0 到 24 之间", "navigationIcon.path coordinates must be between 0 and 24"));
            }
            draws |= !matches!(command, PathCommand::Move(_) | PathCommand::Close);
        }
        if !draws {
            return Err(crate::tr!("navigationIcon.path 至少需要一条直线或曲线", "navigationIcon.path needs at least one line or curve"));
        }
        Ok(Self {
            path,
            background,
            commands,
            background_rgb: [red, green, blue],
        })
    }
}

impl NavigationIcon {
    pub(crate) fn commands(&self) -> &[PathCommand] {
        &self.commands
    }

    pub(crate) fn background(&self) -> [u8; 3] {
        self.background_rgb
    }
}
