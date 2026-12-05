# Arch Map：schema 2 锚点与漂移规范

状态：设计定稿候选（2026-11-26）；仅规格，尚未实现。
关联：[事实层接口规范](fact-layer.md)、[现有地图结构](../SKILL.md)。
原则：复用代码事实，自己掌握架构语义，执行链路保持简单。

## 1. 数据格式和兼容性（P0）

保留 schema: 2、现有 steps（stages[].nodes）、modules、稳定业务编号、retired、history、links、loops、exits 等语义。只做可选字段的兼容扩展。步骤和接口模块均可有 anchors 数组，保留原 code 字符串数组供旧版 CLI、WinUI、PyQt 和 HTML 读取。

一个步骤的增量示例（指纹和提交号仅为示意占位值，实际写入须符合下述格式）：

```json
{
  "id": "C10",
  "title": "核对答案",
  "code": ["worker/answer.py:AnswerWorker.verify_answer"],
  "anchors": [
    {
      "id": "a1",
      "kind": "symbol",
      "file": "src/worker/answer.py",
      "symbol": "AnswerWorker.verify_answer",
      "language": "python",
      "signature_hash": "sha256:<digest>",
      "body_hash": "sha256:<digest>",
      "hash_version": "token-v1",
      "last_verified_commit": "<full Git SHA>"
    }
  ]
}
```

示例假设地图 root 为 src：anchors[].file 相对于实际 Git 工作区根目录；旧 code 相对于地图 root。两者不能混用。路径统一正斜杠，不允许绝对路径、.. 或解析后越出工作区；Windows 比较路径时遵循实际文件系统身份规则，显示保留原大小写。外部地图仍通过显式 --repo 绑定实际源码工作区，不依赖地图文件所在目录猜测。

| 字段 | 约束 |
| --- | --- |
| id | 锚点在其步骤或模块内的稳定标识；新增取新 ID，不重用旧 ID；不随文件移动改变 |
| kind | symbol / file / config；symbol 表示函数、类型、宏等定义；config 用于 .ioc、设备树、启动文件等特定配置项 |
| file | 工作区根相对路径；必填 |
| symbol | 符号全名（含命名空间、类及必要的重载区分）；symbol 类型必填；config 类型表示键或标号；file 类型省略 |
| language | 已知则填写；不把未知语言伪装为已解析 |
| signature_hash / body_hash | 可选；算法前缀 sha256: 后接 64 位小写十六进制；不支持时省略或 null，不造值 |
| hash_version | 指纹存在时必填；token-v1 为首版；不同版本或语言的指纹不可直接比较 |
| last_verified_commit | 最近确认该锚点对应业务意图时的完整 Git commit ID；尚未确认可为 null；不是最近一次查询时间 |

步骤编号（C10 等）和锚点 ID 是不同的身份层。一个步骤可关联多个锚点，允许不同业务步骤关联同一个符号。事实引擎内部 node ID 不作为持久身份；行号仅用于定位，不写成稳定身份。重载、同名函数及多个配置不能仅凭裸函数名合并。配置相关的编译器上下文记录于事实快照，不把某个引擎的数据库结构写进地图。

### 迁移规则

1. 无 anchors 时，仍按 code 读取，展示 legacy/unverified；在显式迁移时用现有 code 查找候选，唯一且可核验的项初始化锚点。歧义项保留旧 code 并提示确认；不静默删项。
2. 完成一个步骤/模块的迁移后，anchors 是该对象代码绑定的唯一真源；code 是按地图 root 生成的兼容投影。更新二者必须一起原子写入；如果旧工具改了 code 导致不一致，提示迁移冲突，不悄悄覆盖。root 外无法用旧 code 表达的路径必须报告，不能伪造。
3. 旧地图读写、where、impact、check、build、export、touched、record 继续工作；尚未迁移的对象保留原能力。旧正则只能作为明确标记的兼容降级，不是精确验证证据。
4. 任何迁移不得重编业务 ID、改写 what / timing / state / modules、删除 retired/history。地图由显式操作或验收确认修改，不因浏览或后台刷新产生 Git 噪音。

## 2. 指纹规范

signature_hash 针对定义头及语义有关的类型、参数、修饰符等；body_hash 针对实际实现体。通过已有语言 tokenizer/parser 对 token 类型、内容与结构做确定性序列化，再算 SHA-256。规范化必须保留语言语义：字符串/字符字面量内部空白、Python 的 INDENT/DEDENT 与必要换行、C/C++ 预处理指令、宏续行、影响语义的 token 边界；只忽略能确定是非语义的格式和普通注释。影响类型检查、构建或工具行为的指令型注释应保留或单独报告。不使用全局去空白/去注释正则，不自行维护通用词法器。

同一语言、相同 normalizer 版本、相同 token 序列产生相同哈希。格式化（非语义空白及普通注释）不得触发实现变化；字面量、运算符、缩进控制流、预处理逻辑的改变应能检测。不能安全规范化时，返回 null 并注明能力缺失；原始文件 hash 可作辅助证据，不能冒充规范化 body_hash。

## 3. 漂移检测和确认

保存已确认的锚点作为基线；每次事实查询针对指定的工作区快照。默认只生成 resolved.anchors 诊断（含 owner_id、anchor_id、status、candidate、flags、reason、evidence、snapshot），不自动覆盖基线。

| status | 含义 |
| --- | --- |
| verified | 唯一定位，现有可用证据匹配；若无指纹不得声称实现未变 |
| relocated | 在新位置唯一可靠定位，且有重命名/符号身份/规范化指纹等独立佐证 |
| changed | 唯一定位，但签名或实现、相关依赖证据变化 |
| ambiguous | 多候选或证据不足以唯一确认，待人/设计 Agent 选择 |
| missing | 索引已刷新且相关范围已覆盖，直接源码复核仍找不到锚点 |
| unverified | legacy、未索引、超时、覆盖不足、编译信息不足、指纹版本不匹配等无法完成验证的状态 |

状态之外用 flags 表达独立变化，例如 moved、signature_changed、body_changed、relations_changed、fingerprint_unavailable。移动和实现同时变化时，不能丢失任一信息。

定位顺序：原文件+全名及签名 → 同一快照内唯一符号 → Git 重命名映射及相同签名/实现指纹 → 调用者、被调用者等上下文提供候选。裸函数名、单个 body_hash 或调用关系相似性均不足以自动确认。只有位置变化且证据充分时可建议自动迁移；涉及业务意图改变、多个候选、找不到锚点时由 Claude 设计负责人或用户确认。不能从“函数还存在”推导“业务架构一致”。

刷新界面不写地图；显式迁移/接受变更时才更新锚点、code 投影和 history。last_verified_commit 仅在基线确认到一个已提交版本时更新；对尚未提交的内容用事实快照中的 worktree fingerprint 标识，不谎称已在 HEAD 中确认。验收后若合入得到不同 commit，应以合入实际内容重新核验后记录。

## 4. 关系证据

每条新增关系、推导关系或定位证据均可带 evidence: compiler | graph | adapter | manual，并附 source/ref（文件、行号、配置键、引擎和版本等）。旧语义 links/loops 默认按 manual 展示；旧自动连线保留 legacy 标签，不升级为 compiler。

另用 certainty: resolved | inferred | unknown 表示确定性；evidence 是来源而不是准确率等级。compiler 也可能因条件编译或动态分派不完整，manual 可能已经设计确认。若多个来源支持同一关系，可在 evidence_details 保留补充证据。无法确认的关系不标为已验证。UI 可用不同线型/颜色表达来源和确定性，不能只靠颜色。

区分三个图：业务流（稳定步骤/交接）、代码调用（符号）、领域接口（外设/服务/数据）。原 archmap impact 仍查询业务/接口图；底层代码影响见事实层 impact，不将代码调用直接写成业务控制流。

## 5. 验收和现有代码落点

- P0：scripts/anchors.py 实现基线/候选/状态；scripts/archmap.py 接入兼容读取、check 和 export；win/Model/MapData.cs 支持新增 DTO，UI 显示最少的状态和理由。保持三种现有查看方式兼容，不要求同时重做全部 UI。
- P0 用例：原 schema 2 地图仍可 build；同名/重载不误选；文件/符号移动、重命名、删除、签名变化、跨文件调用关系变化有正确状态；纯格式化无 changed；字符串、Python 缩进、宏续行的语义变化可检测；缺失引擎或索引不可用显示 unverified 而非 missing。
- P1：任务工作区修改后，即使 HEAD 未变，也能依据新快照检测漂移；禁止拿主工作区数据验收；验证过程中变动则要求重新刷新。主工作区及任务 worktree 生命周期遵从事实层规范。
- P1：旧正则逐步退为兼容后备；嵌入式领域适配保持 CubeMX、RTOS、DMA、NVIC 等语义，不另写通用解析器。
- 对照真实 Answer Agent 和至少一个真实 STM32/CubeMX 工程，提供修改前后快照、定位证据、预期与实际结果。未执行的固件编译、硬件验证或实测明确标出。

非目标：自动证明架构业务语义正确、自动修复所有漂移、支持全部语言的精确分析、把地图变成通用 IDE。
