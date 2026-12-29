# 《逐风》像素素材与特效

v1.4.0 的图标、地标、首领徽章和特效使用 [Agent Sprite Forge](https://github.com/0x0funky/agent-sprite-forge/tree/76e432ef1901)（v1.1.3）的 `codeart2d` 工具从本目录的原创规格烘焙生成。素材由代码绘制，未使用图像模型。工具由 0x0funky 发布，许可为 [MIT](https://github.com/0x0funky/agent-sprite-forge/blob/76e432ef1901/LICENSE)。游戏运行和常规编译均无需安装该工具。

| 文件 | 输出 | 用途 |
| --- | ---: | --- |
| `armory.pixelspec.json` | 21 × 32×32 | 六种武器、被动、稀有强化与补给 |
| `isles.pixelspec.json` | 9 × 48×48 | 灯塔、风车、雷达站、港口、火山、遗迹、冰峰、塔楼和石碑 |
| `admirals.pixelspec.json` | 11 × 32×32 | 九位海区首领徽章与左右翼舱完好/破甲状态图标 |
| `sky.fx.json` | 84 × 72×72 | 命中、爆炸、电弧、冰环、飞刃、脉冲、维修、破甲（`shatter`）、联动（`link`）与觉醒（`awaken`） |

[v1.3.0 发行页美术包](https://github.com/MachenmingA/sky-rally/releases/download/v1.3.0/SkyRally-Art-1.3.0.zip) 含当时版本的透明 PNG、动画时间线、预览图、质量报告及源规格。本地重建目录中的 `fx/frames` 保存无标记原帧，`review` 中的参考线和锚点只用于核对。

## 重建

本工作区已通过 `tools/install_skills.py --apply --dest .agents/skills` 仅在本项目内安装 Agent Sprite Forge v1.1.3 全部 5 项公开技能（已在 `.git/info/exclude` 排除 `.agents/`，不污染全局技能目录与仓库提交），并在 `.venv` 中安装依赖（`numpy`、`Pillow`、`scipy`、`resvg-py==0.5.0`）。在 Windows 的项目根目录执行：

```powershell
.venv/Scripts/python.exe -B art/pack.py .agents build/baked-v14
```

若在新克隆的目录中复现，也可先克隆 Agent Sprite Forge 并用 `install_skills.py --apply --dest .agents/skills` 安装到本地（或直接将源目录作为 `pack.py` 第一个参数）。为避免覆盖此前的预览，重复生成时请给最后一条命令指定一个新的输出目录。

`pack.py` 对三份 PixelSpec 运行 `render_pixelspec.py`，对特效运行 `fx_build.py --backend resvg_py --build-clips`。四个任务均启用 `--strict-qc`。打包前还会核对来源、规格摘要、尺寸、透明度、调色板、帧名和时长。

每个非透明同色像素段用四个字节表示，依次是横坐标、纵坐标、长度和游戏调色板索引。共 125 帧，打包后 `src/sprites.bin` 为 74,792 字节，SHA-256 为 `8220214f6a9f065156742c6ce9d6a20f4d3ed59dc2b422b0c367a8021656a1e7`。帧偏移、地标与徽章基准索引、累计时长、命中点与配色保存在 `src/atlas.rs`。两份文件随源码提交。

## 游戏如何使用素材

- `src/forge.rs` 只读取当前帧需要的像素段。动画以战斗时钟推进，依据时间线的命中事件显示首个接触帧。飞刃的前摇由实际环绕运动承担。
- `src/coast.rs` 在地标上叠加旋转的扇叶、雷达和烟柱，并按所在海区调整环境色。
- `src/arena.rs` 与 `src/breakup.rs` 把短帧动画与弹道、碎片、翼舱坠海、海面冲击波和分段爆燃叠加。视觉效果独立于战斗随机数。
- `src/battle_ui.rs` 在首领顶部面板左侧绘制对应海区首领徽章和左右翼舱破甲状态图标。
- 主角仍使用 `assets.py` 生成的三维网格，机翼倾斜、投影和螺旋桨转动由 Rust 计算。游戏运行时无需读取 JSON 或解码 PNG。

添加新图标或效果时，同步更新 `pack.py` 的名称顺序与 `src/forge.rs` 的索引。重建后按 [验收步骤](../PERF.md) 对照高清和轻量两种画面。
