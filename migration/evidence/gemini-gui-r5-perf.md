# Gemini 前端专项 · gui-r5-perf

2026-11-29，Antigravity CLI 1.5.20，实际模型 `gemini-4-neon-xhigh`。会话 `a50b77cc-cf9c-484f-ad35-18b7bdc8ed08`，状态 SUCCESS，174.4 秒。

原始供应商事件流 SHA-256 为 `a3ee1c02a9ca20c3bbc3a64fe73682dfe399ea04492a447ca84b2203b50deea4`。完成的工具只读了以下冻结材料：frames.csv, profile.json, profile.py, spec-performance.txt。

| 审查资料 | SHA-256 |
| --- | --- |
| frames.csv | `f61347ba7d676d1228601749349f78e7bcc3a66fda6c19f75fabe6ed3ee101c0` |
| profile.json | `8590bf1ce7aa962f6693ee918004b8b775e2dbdde9be077b80cbf5c061ee1647` |
| profile.py | `cb891e3075e7a6926a4dcd1d50319bc65068b3c435ef23d684934b93e0ef0744` |
| spec-performance.txt | `bd5662d9a4c946d117ea659dd1b7bdac03b027a92e43eaacc85222cca90fe50e` |

## 供应商结论

### 阶段结论（仅审 D9/P3 性能证据）
**暂不通过（部分佐证，待补测复审）**。本结论仅据 spec-performance.txt、profile.json、frames.csv 与 profile.py 作出，不推测未见实现，亦不代签整版或 D9 其余项。

### 四类口径区别
1. **CPU 时长**：`previous_cpu_ms` 仅计 eframe 单帧 CPU 侧耗时，不含 GPU 执行、驱动排队与 DWM 合成。
2. **用户事件间隔**：按需重绘下 `frame_interval_ms` 为两次回调墙钟间隔；profile.py 在 `pan_zoom` 10.7 秒仅注入 83 次鼠标输入、`fold_and_select` 仅 6 轮且带 130ms 休眠，使 p95（69.66ms、279.31ms）混入事件间静默等待，既不能证明流畅也不能直接判卡顿。
3. **实际 GPU present**：指帧经 GPU 渲染并由 DWM 真正上屏的呈现间隔。现证据完全缺失，且系统列有三张显卡（含虚拟显示适配器），未记录实际渲染卡与显示器刷新率。
4. **窗口启动与可交互**：`launch_to_accessible_window_ms`（3563ms）为 UIA 等待窗口可见且在 profile.py 中混入计算 exe 哈希后的外部耗时，不等同首帧上屏并可响应输入，亦未分冷热启动。

### 已证与未证
- **已证**：Release 1000 节点合成中文图（120 DPI、无 agent）空闲 10 秒 0 帧、CPU 0.0 秒、工作集约 123.8 MiB，证实空闲不持续重绘；交互期 CPU 侧开销较低（`pan_zoom` p95 1.042ms，`fold_and_select` p95 5.761ms、峰值 12.91ms）。
- **未证**：连续交互的真实 GPU present 与 60Hz/120Hz 预算达成；实际渲染卡与刷新率；冷热分离的启动到可交互；100 节点、实际大图、索引查询及长日志场景。

### 最小现场补测
1. **连续高频平移缩放 + PresentMon 同屏采帧**（固定物理屏刷新率与实际 GPU，覆盖 100/1000/实际大图）：剥离事件间隔污染，证明真实 GPU present p95 能否满足 16.67ms/8.33ms 预算。
2. **冷/热启动到可交互埋点**（进程启动至首帧 present 且首次输入响应，剥离 UIA 等待与哈希耗时）：证明符合 P3 口径的冷热可交互启动时间。
3. **索引查询与长日志实测**（同机同项目 Release）：补齐 P3 剩余必测项，无条件项明确标“未验证”。

