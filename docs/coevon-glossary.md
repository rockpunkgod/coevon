# Coevon 术语表（六种语言）

v4.0 方案第 3 节要求先定术语表，再翻全部文字。中文是原文，其余五种按这张表译，全程统一。地图里的内容（段名、步骤名、说明）是项目自己的，不按这张表改。

翻译：Claude Code（claude-opus-5-5），从英文译、对照中文原文；复核：Claude（claude-opus-5-5，只读），逐种语言对照这张表审，并抽一部分回译。最终验收：你。

## 地图

| 中文 | English | Français | Español | Русский | العربية |
|---|---|---|---|---|---|
| 地图 | map | carte | mapa | карта | خريطة |
| 全图 | Map | Carte | Mapa | Карта | الخريطة |
| 流程 | flow | flux | flujo | поток | التدفق |
| 段 | stage | section | sección | раздел | قسم |
| 步骤 | step | étape | paso | шаг | خطوة |
| 接口 | interface | interface | interfaz | интерфейс | واجهة |
| 接口模块 | interface module | module d'interface | módulo de interfaz | модуль интерфейса | وحدة واجهة |
| 主路 | main path | chemin principal | ruta principal | основной путь | المسار الرئيسي |
| 交接 | handoff | passage | traspaso | передача | التسليم |
| 回路 | loop | boucle | bucle | цикл | حلقة |
| 出口 | exit | sortie | salida | выход | مخرج |
| 执行线 | lane | couloir | carril | дорожка | مسار تنفيذ |
| 草图 | draft | ébauche | borrador | черновик | مسودة |
| 下游 / 上游 | downstream / upstream | aval / amont | aguas abajo / aguas arriba | вниз по потоку / вверх по потоку | المصب / المنبع |
| 波及 | reach | portée | alcance | охват | النطاق المتأثر |
| 代码位置 | code location | emplacement du code | ubicación del código | место в коде | موضع الكود |
| 下钻 / 进入 | enter | entrer | entrar | войти | الدخول |

## 人和 Agent 一起做

| 中文 | English | Français | Español | Русский | العربية |
|---|---|---|---|---|---|
| 待办清单 | to-do list | liste à faire | lista de pendientes | список дел | قائمة الأعمال |
| 待办条目 | to-do item | élément de la liste à faire | elemento pendiente | пункт списка дел | عنصر / عناصر |
| 改动 | changes | modifications | cambios | изменения | التغييرات |
| 改动单 / 单子 | change order / order | ordre de modification / ordre | orden de cambio / orden | заявка на изменение / заявка | طلب تغيير / طلب |
| 待你决定 | Waiting for you | En attente de vous | Esperándote | Ждёт вас | بانتظارك |
| 方案 | plan | plan | plan | план | خطة |
| 技术计划 | technical plan | plan technique | plan técnico | технический план | خطة تقنية |
| 业务需求 | requirement | besoin métier | requisito | требование | متطلب |
| 问答 | Ask | Question | Preguntar | Вопрос | سؤال |
| Agent | agent | agent | agente | агент | الوكيل |
| 地图更新 | map update | mise à jour de la carte | actualización del mapa | обновление карты | تحديث الخريطة |
| 地图提案 | map proposal | proposition de carte | propuesta de mapa | предложение по карте | اقتراح للخريطة |
| 函数归类 | functions to place | classement des fonctions | clasificación de funciones | размещение функций | تصنيف الدوال |
| 仓库组 | repo group | groupe de dépôts | grupo de repositorios | группа репозиториев | مجموعة المستودعات |
| 系统图 | system map | carte du système | mapa del sistema | карта системы | خريطة النظام |
| 组装 | assembly | assemblage | ensamblaje | сборка | التجميع |
| 后台服务 | background service | service d'arrière-plan | servicio en segundo plano | фоновая служба | الخدمة الخلفية |

## 严格流程（扩展）

| 中文 | English | Français | Español | Русский | العربية |
|---|---|---|---|---|---|
| 严格流程 | strict workflow | processus strict | flujo estricto | строгий процесс | سير العمل الصارم |
| 任务中心 / 任务 | Tasks / task | Tâches / tâche | Tareas / tarea | Задачи / задача | المهام / مهمة |
| 派工 | dispatch | répartir | asignar | распределить | الإسناد |
| 阶段 | phase | phase | fase | фаза | مرحلة |
| 先后顺序 | Sequence | Séquence | Secuencia | Порядок | الترتيب |
| 轮 / 轮次 | round | tour | ronda | раунд | جولة |
| 实施 | implementation | implémentation | implementación | реализация | التنفيذ |
| 验收 | review | validation | revisión | приёмка | المراجعة |
| 逐条验收 | item-by-item review | validation point par point | revisión punto por punto | поэлементная приёмка | مراجعة بندًا بندًا |
| 验收标准 / 验收条件 | acceptance criteria / conditions | critères / conditions de validation | criterios / condiciones de aceptación | критерии / условия приёмки | معايير / شروط القبول |
| 签收 | sign-off | approbation finale | aprobación final | подписание | الاعتماد |
| 交付单 | delivery note | note de livraison | nota de entrega | отчёт о сдаче | مذكرة التسليم |
| 退回 | send back | renvoyer | devolver | вернуть | إعادة |
| 提交（Git） | commit | commit / créer un commit | commit / hacer un commit | коммит / создать коммит | إيداع |
| 合入 | merge | fusionner | fusionar | слить | دمج |
| 撤回（合入） | revert | annuler | revertir | откатить | التراجع |
| 红线 | red lines | lignes rouges | líneas rojas | красные линии | الخطوط الحمراء |
| 必需测试 | required tests | tests obligatoires | pruebas obligatorias | обязательные тесты | الاختبارات المطلوبة |
| 冻结参数 | frozen settings | paramètres figés | ajustes congelados | зафиксированные параметры | الإعدادات المجمّدة |
| 越界 | out of bounds | hors périmètre | fuera de alcance | за пределами | خارج النطاق |
| 工作树 | worktree | worktree | worktree | worktree | worktree |
| 接力 | hand over | passer le relais | relevar | передать | تسليم المهمة |
| 活动流 | activity | activité | actividad | активность | النشاط |
| 用量 | usage | consommation | uso | расход | الاستهلاك |
| 推理强度 | reasoning effort | effort de raisonnement | esfuerzo de razonamiento | глубина рассуждений | جهد الاستدلال |
| 外部台账 | external tracker | suivi externe | gestor externo | внешний трекер | المتتبع الخارجي |

## 写法

- 说人话，说清怎么办；按钮用动词开头，短。和中文原文一样，不说“请”字堆砌的客套。
- 法文、西班牙文用对方习惯的标点：法文在 `:`、`;`、`?`、`!` 前留一个空格；西班牙文问句用 `¿…?`。
- 俄文和阿拉伯文的数量词按 CLDR 单复数类别分开写（俄文 one/few/many/other，阿拉伯文 zero/one/two/few/many/other）。
- 阿拉伯文窗口从右往左；地图画布不镜像，执行顺序仍从左往右读。
- Codex、Claude、Gemini、VS Code、Git、JSON、MCP、worktree 这些名字不译。
