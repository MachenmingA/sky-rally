# 《逐风》像素素材与特效

v1.3.0 的图标、地标和特效使用 [Agent Sprite Forge](https://github.com/0x0funky/agent-sprite-forge/tree/6b4e565a14712af701d94acd13cdbbeb1633d14a) 的 `codeart2d` 工具从本目录的原创规格烘焙生成。素材由代码绘制，未使用图像模型。工具由 0x0funky 发布，许可为 [MIT](https://github.com/0x0funky/agent-sprite-forge/blob/6b4e565a14712af701d94acd13cdbbeb1633d14a/LICENSE)。游戏运行和常规编译均无需安装该工具。

| 文件 | 输出 | 用途 |
| --- | ---: | --- |
| `armory.pixelspec.json` | 21 × 32×32 | 六种武器、被动、稀有强化与补给 |
| `isles.pixelspec.json` | 9 × 48×48 | 灯塔、风车、雷达站、港口、火山、遗迹、冰峰、塔楼和石碑 |
| `sky.fx.json` | 57 × 72×72 | 命中、爆炸、电弧、冰环、飞刃、脉冲与维修 |

[发行页美术包](https://github.com/MachenmingA/sky-rally/releases/download/v1.3.0/SkyRally-Art-1.3.0.zip) 含透明 PNG、动画时间线、预览图、质量报告及源规格。包内 `baked/fx/frames` 保存无标记原帧，`review` 中的参考线和锚点只用于核对。

## 重建

在 Windows 的项目根目录执行下列命令。推荐 Python 3.12。下例用独立的虚拟环境安装构建工具。为避免覆盖此前的预览，重复生成时请给最后一条命令指定一个新的输出目录。

```powershell
git clone https://github.com/0x0funky/agent-sprite-forge.git ../agent-sprite-forge
git -C ../agent-sprite-forge switch --detach 6b4e565a14712af701d94acd13cdbbeb1633d14a
python -m venv .venv
.venv/Scripts/python.exe -m pip install -r ../agent-sprite-forge/requirements.txt -r ../agent-sprite-forge/requirements-codeart.txt "resvg-py==0.5.0"
.venv/Scripts/python.exe -B art/pack.py ../agent-sprite-forge build/baked-13
```

`pack.py` 对两份 PixelSpec 运行 `render_pixelspec.py`，对特效运行 `fx_build.py --backend resvg_py --build-clips`。三个任务均启用 `--strict-qc`。打包前还会核对来源、规格摘要、尺寸、透明度、调色板、帧名和时长。

每个非透明同色像素段用四个字节表示，依次是横坐标、纵坐标、长度和游戏调色板索引。共 87 帧，打包后 `src/sprites.bin` 为 47,696 字节，SHA-256 为 `5dc11ee281f053602e3e7a7d17b36dabbefd96d75d89b0df1b8a11a1f57f2b1c`。帧偏移、累计时长、命中点与配色保存在 `src/atlas.rs`。两份文件随源码提交。

## 游戏如何使用素材

- `src/forge.rs` 只读取当前帧需要的像素段。动画以战斗时钟推进，依据时间线的命中事件显示首个接触帧。飞刃的前摇由实际环绕运动承担。
- `src/coast.rs` 在地标上叠加旋转的扇叶、雷达和烟柱，并按所在海区调整环境色。
- `src/arena.rs` 与 `src/breakup.rs` 把短帧动画与弹道、碎片、海面冲击波和分段爆燃叠加。视觉效果独立于战斗随机数。
- 主角仍使用 `assets.py` 生成的三维网格，机翼倾斜、投影和螺旋桨转动由 Rust 计算。游戏运行时无需读取 JSON 或解码 PNG。

添加新图标或效果时，同步更新 `pack.py` 的名称顺序与 `src/forge.rs` 的索引。重建后按 [验收步骤](../PERF.md) 对照高清和轻量两种画面。
