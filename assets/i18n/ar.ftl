# Coevon's interface in Arabic. The same ids as zh-CN.ftl, which is the original; the window and the
# background service read the same file. Translated from the English, with the original beside it.

app-name = Coevon

## Feature map
nav-guide = خريطة الميزات
nav-guide-tip = استكشف المشروع وحدد ما يجوز للذكاء الاصطناعي تعديله
guide-intro = افتح الميزات التي تريد تعديلها. راجع الشيفرة في التفاصيل.
guide-count = عدد الميزات · { $count }
guide-search = ابحث عن ميزة أو صفحة أو ملف
guide-plan = التعديلات المطلوبة
guide-locked = كل الميزات مقفلة. اختر ميزة للبدء.
guide-green = قابل للتعديل
guide-red = مقفل
guide-diagnose = فحص المشروع
guide-diag-search = ابحث عن طلب أو حقل أو ملف
guide-diag-issues = حالات عدم التطابق · { $errors }   تحتاج للمراجعة · { $review }
guide-diag-count = طلبات التطبيق المتطابقة · { $messages }   طلبات الويب المتطابقة · { $web }
guide-diag-note = وسّع النتيجة لرؤية موقعها. يشمل الفحص الأسماء والحقول وبعض الأنواع والمسارات والترجمات. تحقّق من السلوك عند التشغيل.
guide-diag-limited = بعض الفحوص أو النتائج محدودة.
guide-diag-changed = تغيّر نطاق الميزات. اختر مجددًا الميزات المسموح بتعديلها.
guide-diag-none = لم يُعثر على طلبات مدعومة. لا يعني ذلك أن المشروع خالٍ من المشكلات.
guide-diag-empty = لا توجد نتائج مطابقة.
guide-diag-refresh = إعادة الفحص
guide-diag-source = الطلب أو المرجع
guide-diag-receiver = تعريف الطلب
guide-diag-schema = الحقول المتوقعة
guide-diag-handler = معالج الطلب
guide-diag-candidate = تطابق محتمل
guide-diag-missing = الحقول الناقصة · { $keys }
guide-diag-extra = الحقول الإضافية · { $keys }
guide-diag-matched = الطلب متطابق
guide-diag-unknownmethod = المستقبِل لا يعرف هذا الطلب. تحقّق من الاسم.
guide-diag-missingfields = بعض الحقول المطلوبة غير موجودة.
guide-diag-rejectedfields = سيرفض المستقبِل هذه الحقول الإضافية.
guide-diag-extrafields = قد يتجاهل المستقبِل هذه الحقول غير المعلنة.
guide-diag-conditionalfields = بعض الفروع فقط تُرسل الحقول المتوقعة.
guide-diag-unverified = تعذّر التحقّق من اسم الطلب أو حقوله من الشفرة.
guide-diag-ambiguousserver = يوجد أكثر من مستقبِل محتمل.
guide-diag-ambiguoussender = يوجد أكثر من مرسِل محتمل.
guide-diag-noserver = لم يُعثر على مستقبِل مطابق.
guide-diag-nosender = وُجد المستقبِل، لكن تعذّر تحديد موضع الإرسال في تطبيق سطح المكتب.
guide-diag-requestenvelope = يبدو أن أحد الحقول الرئيسية للطلب مفقود. تحقّق من اسم الطريقة والمعاملات.
guide-diag-replyid = تنتظر النافذة الرد حسب المعرّف. تحقّق من أن الحقل id يخصّ هذا الطلب.
guide-diag-reply = موضع قراءة معرّف الرد
guide-trace-open = تحديد موضع الخطأ
guide-trace-paste = ألصق السطور التي تتضمن أسماء الملفات وأرقام السطور
guide-trace-local = يتم البحث محليًا. أزل البيانات الخاصة أولًا.
guide-trace-find = بحث
guide-trace-back = رجوع
guide-trace-note = المواضع بترتيب ظهورها في سجل الخطأ. تحقّق من إصدار الشفرة فقد تتغير أرقام السطور.
guide-trace-empty = لم يُعثر على مواضع في المشروع. راجع المسارات وأرفق أسماء الملفات وأرقام السطور.
guide-trace-range = هذا السطر غير موجود في الملف. تحقّق من الإصدار.
guide-trace-unavailable = تعذّرت قراءة الملف أو حجمه كبير جدًا.
guide-trace-steps = الخطوات التي تشير إلى هذا الملف
guide-trace-limited = تظهر أول 64 نتيجة فقط.
guide-trace-long = تجاوز الحجم 256 كيبيبايت. ألصق مكدس الاستدعاءات فقط.
guide-diag-unmatchedrequest = لا توجد واجهة تطابق طريقة الطلب ومساره معًا.
guide-diag-ambiguousrequest = تتطابق عدة واجهات. تحقّق من الواجهة المستخدمة.
guide-diag-unresolvedimport = تعذّر العثور على المكوّن أو الدالة المحلية.
guide-diag-skippedfile = تعذّرت قراءة الملف أو تحليله.
guide-diag-dynamicrequest = تتحدّد طريقة الطلب أو مساره عند التشغيل.
guide-diag-methodmismatch = عُثر على هذا المسار مع الطرق التالية فقط · { $methods }
guide-diag-unobserved = لم يُعثر على استدعاء من التطبيق · { $count }
guide-diag-nodesktopcall = لم يظهر في شفرة التطبيق المفحوصة. قد تستخدمه الاختبارات أو برامج أخرى.
guide-diag-draft = خارج الخريطة الأولى · { $count }
guide-diag-withoutfunctions = لم تُعرف أي دالة عند إنشاء الخريطة.
guide-diag-unreached = لم تصل خطوات الخريطة الأولى إلى هذا الملف.
guide-diag-notindexed = تعذّرت قراءة الملف عند إنشاء الخريطة.
guide-diag-translationcount = عدد الرسائل المقروءة { $count } في { $files } من ملفات اللغة
guide-diag-invalidtranslation = تعذرت قراءة الترجمة. راجع الأقواس والمسافات البادئة وصيغ الجمع.
guide-diag-duplicatetranslation = عُرِّفت هذه الرسالة مرتين في الملف نفسه.
guide-diag-missingtranslation = توجد هذه الرسالة بلغة أخرى. تحقّق من الحاجة إلى ترجمتها هنا.
guide-diag-translationvariables = تختلف المتغيرات بين اللغات.
guide-diag-varmissing = المتغيرات الناقصة · { $keys }
guide-diag-varextra = المتغيرات الزائدة · { $keys }
guide-diag-translation = ملف اللغة
guide-diag-reference = موضع المقارنة
guide-diag-typemismatch = نوع القيمة لا يتوافق مع ما يتوقعه المستلم.
guide-diag-types = يتوقع الحقل { $field } نوع { $expected } وتلقّى { $actual }.
guide-type-text = نص
guide-type-number = عدد
guide-type-boolean = قيمة منطقية
guide-type-list = قائمة
guide-type-object = كائن
guide-type-null = قيمة فارغة
guide-pending = محدّد ومقفل
guide-unpick = إلغاء تحديد الميزة
guide-picked = تم تحديد { $names }
guide-lock = قفل الميزة
guide-unlock = اسمح بتعديل الميزة في النسخة التجريبية
guide-readonly = للعرض فقط
guide-allowed = يسمح بتعديل { $names }
guide-affects = قد يؤثر على { $names }
guide-handles = يعالج طلبات من { $names }
guide-shows = يعرض { $names }
guide-requests = يرسل طلبات إلى { $names }
guide-page-name = صفحة { $name }
guide-api-name = واجهة { $name }
guide-check = تحقق أيضا من { $names } بعد التعديل
guide-affected-all = عرض التأثير · { $count } ميزة
guide-impact-limited = قائمة التأثيرات غير كاملة. راجع الشفرة والاختبارات.
guide-filter-all = الكل
guide-filter-pages = الصفحات
guide-filter-api = واجهات API
guide-filter-selected = المحدّد
guide-filter-impact = المحدّد والمتأثر
guide-allowed-count = حددت { $count } ميزة. راجعها في «المحدّد».

guide-goal = ما التغيير المطلوب؟
guide-original = الهدف الأصلي
guide-placeholder = مثلا، إرسال إيصال واحد فقط بعد الدفع
guide-trial = تجربة
guide-undo = تراجع
guide-undo-tip = نفحص التعارضات أولا. لن نتراجع عن التغيير المدمج إلا بعد تأكيدك.
guide-undo-pick = عن أي تغيير تريد التراجع؟
guide-undo-preview = تحقق من إمكانية التراجع
guide-nothing = لا توجد تغييرات مدمجة للتراجع عنها
guide-preview-note = جرّب في نسخة. يتحدث المشروع بعد تأكيد الدمج.
guide-details = التفاصيل
guide-raw = تصدير فروقات Git الكاملة
guide-raw-saved = حُفظت الفروقات في مجلد المهمة
guide-evidence = عرض الأدلة
guide-inspect-map = خريطة الشيفرة
guide-rebuild-map = إعادة بناء الخريطة
guide-rebuild-map-tip = أنشئ مسودة جديدة من الشيفرة الحالية وافتحها مع الاحتفاظ بالخريطة الأصلية.
guide-clear = قفل الكل
guide-reading = جار تحديد الميزات والصفحات…
guide-empty = لا توجد ميزات مطابقة. افتح خريطة الشيفرة.
guide-more = عرض المزيد (المتبقي { $count })
guide-file-count = الملفات المسموح بتعديلها · { $count }
guide-locked-files = ملفات مشتركة لا تزال مقفلة
guide-stays-locked = تظل الملفات المشتركة مع { $names } مقفلة.
guide-shared-only = إحدى الميزات بلا ملفات متاحة. راجع الملفات المشتركة أو ألغ تحديدها.
guide-shared-file = ملف { $file } مقفل بسبب ميزة أخرى. تحقق من اختيارك.
guide-no-links = لم نعثر على روابط أخرى. تحقق من التطبيق.
guide-incomplete = ملفات متخطاة · { $skipped }. مراجع غير مطابقة · { $unmatched }. قد تكون الآثار غير مكتملة.
guide-limited = تظهر بعض الروابط فقط. راجع خريطة الشيفرة.
guide-not-mapped = وجدنا الميزة في الشيفرة دون خطوة مطابقة في الخريطة. يمكنك عرضها دون منح إذن التعديل.
guide-pin = إضافة إلى الخريطة
guide-pin-info = سيتغير ملف الخريطة أدناه فقط دون تعديل الشيفرة. سيؤدي الحفظ إلى قفل جميع الميزات مع الاحتفاظ بهدفك.
guide-pin-inside = الخريطة داخل مشروعك. سيبقى تعديلها دون تسجيل في Git.
guide-pin-added = تمت الإضافة إلى الخريطة. اختر «مقفل» عندما تريد تجربة تعديل.
guide-stale = تغيرت الخريطة. أعد فتح المشروع.
guide-unavailable = الميزات غير متاحة حاليا. يمكنك فتح خريطة الشيفرة.
guide-retry = إعادة التحميل
guide-enable = تفعيل التجارب
guide-enable-note = سيستخدم Coevon نسخة مستقلة ويتحقق من النطاق والمراجعة قبل الدمج.
guide-confirm = تأكيد التجربة
guide-confirm-copy = إنشاء نسخة تجريبية
guide-copy = لن يتغير المشروع الأصلي
guide-confirm-note = بعد إنشاء النسخة شغّل الذكاء الاصطناعي من المهام. لا تقبل تغييرات خارج النطاق.
guide-role-details = النماذج والمراجعة والملفات
guide-review-pending = أكمل المراجعة المعلقة أولا.
guide-note-required = صف التغيير بما بين حرف واحد و٢٠٠٠ حرف.

guide-explain = شرح بالذكاء الاصطناعي
guide-explain-tip = راجع السياق واختر نموذجا في المحادثة. قد تترتب تكلفة عند الإرسال.
guide-explain-which = ما الميزة التي تود فهمها؟ لا داعي لإلغاء قفلها.
guide-draft = معاينة السؤال
guide-keep-draft = حافظنا على المحادثة. أنه الرد أو المسودة أولا.
guide-prompt = اشرح { $names } ببساطة. اقترح أسماء قصيرة ووضح الاستخدام والصفحات أو الإجراءات التي قد تتأثر وخطوة اختبار يدوية. استشهد فقط بالمعلومات المرفقة وبيّن الشكوك ولا تعدل الملفات.

guide-report = تقرير التحقق
guide-clean = تم التحقق. كل التعديلات ضمن النطاق المسموح.
guide-unknown = لم نتحقق بعد من نطاق التعديلات.
guide-scope-error = فشل التحقق من النطاق. افتح التفاصيل لمعرفة السبب.
guide-stop = تم منع الدمج
guide-resolve = استعد الملفات المقفلة أولًا
guide-preflight-failed = لم تُنشأ نسخة للتجربة
guide-preflight-help = تعذر التحقق من أداة محلية أو صلاحية. راجع التفاصيل ثم تحقق من الأدوات وإعدادات المراجعة أدناه.
guide-switch-help = لم تجتز الأداة الحالية فحص عزل الملفات. يؤدي اختيار Codex إلى إعادة فحص الأذونات دون تشغيل نموذج أو تغيير الإعدادات الافتراضية.
guide-switch = استخدام Codex لدور { $role } هذه المرة
guide-preflight-ok = نجحت الفحوصات المحلية. إنشاء النسخة لا يشغل الذكاء الاصطناعي.
guide-outside = غيرت التجربة { $names } دون إذن. راجع التفاصيل.
guide-changed = { $names } · الملفات المعدلة { $count }
guide-file-change = الملفات المعدلة · { $count }
guide-said = وصف المنفذ · { $note }
guide-no-tests = لم تحدد اختبارات. تحقق يدويا.
guide-failed = اختبارات فاشلة · { $names }
guide-test-count = اختبارات نجاحها مؤكد · { $passed } / { $total }
guide-manual = جرّب «{ $names }» في بيئة اختبار. قارن النتيجة بالهدف وكرر إجراء كان يعمل من قبل.
guide-page-check = افتح { $page } في بيئة اختبار وجرّب «{ $names }» ثم أعد تحميل الصفحة وتحقق من النتيجة.

guide-connect = ربط أدوات الذكاء الاصطناعي
guide-editor-pick = اختر أداة محلية
guide-global = سيجري تحديث إعداداتك الشخصية. ستتمكن كل نوافذ الأداة من قراءة المشروع عبر Coevon. سنحفظ نسخة احتياطية من الملف الموجود.
guide-local = إعداد Claude Code لك في هذا المشروع فقط. الوصول عبر Coevon للقراءة فقط.
guide-editor-none = لم نعثر على Cursor أو Windsurf أو Claude Code. ثبّت وافتح أداة ثم أعد المحاولة.
guide-editor-save = إعداد القراءة فقط
guide-editor-saved = تم حفظ الإعدادات. أعد تحميل الأداة وتأكد من تفعيل Coevon.
guide-editor-same = المشروع معد مسبقا. لم نغير شيئا.
guide-backup = حفظت الإعدادات السابقة في { $file }
guide-editor-missing = لم نجد الأداة. تحقق من التثبيت.
guide-editor-home = تعذر العثور على مجلد المستخدم.
guide-editor-invalid = حافظنا على الإعدادات. تحقق من المسار وتنسيق JSON.
guide-editor-conflict = يوجد اتصال آخر أو تغيرت الإعدادات للتو. لم نستبدل شيئا.
guide-editor-rollback-incomplete = تعذّر التراجع عن بعض التغييرات. تحقّق من هذه الملفات قبل إعادة المحاولة.
guide-editor-claude = لا يشغّل Coevon برنامج Claude Code لإعداده. استخدم mcp-config لعرض إعدادات القراءة فقط لهذا المشروع وإضافتها يدويًا بالطريقة التي تثق بها.
guide-agent-intro = أضف دليلاً قصيرًا للمشروع يساعد الذكاء الاصطناعي على تحديد نقطة البدء وفحص التأثير وقراءة الأسطر اللازمة. تبقى التعليمات الموجودة كما هي.
guide-agent-fallback = لم نكتشف أدوات. يمكنك إضافة ملف AGENTS.md مشترك.
guide-agent-protect = تقييد التعديلات المباشرة بالملفات المحددة
guide-agent-select = اختر الميزات القابلة للتعديل على الخريطة أولاً. يتطلب الملف المشترك تحديد جميع ميزاته.
guide-agent-limit = تسري هذه الحدود على التعديلات المباشرة في { $tools }. عدد الملفات المسموحة { $count }. فعّل الخطافات في الأداة. لا يشمل الفحص أوامر الطرفية وطرق الكتابة الأخرى.
guide-agent-saved-scope = حُفظ النطاق للأدوات { $tools }. عدد الملفات { $count }. اترك المربع فارغًا للاحتفاظ بالاختيار.
guide-agent-current = الملفات المسموحة سابقًا
guide-agent-local-paths = تستخدم قيود التعديل هذه الملفات في المشروع. راجع المسارات المحلية قبل تثبيت التغييرات.
guide-agent-mcp = توصيل أداتَي MCP للقراءة فقط
guide-agent-project-mcp = ستُضاف إعدادات MCP للقراءة فقط إلى المشروع. راجع المسارات المحلية قبل تثبيت التغييرات.
guide-agent-apply = إعداد المشروع
guide-agent-off = إزالة القيود
guide-agent-off-note = ستُزال قيود Coevon على التعديل المباشر مع الاحتفاظ بدليل المشروع واتصالات القراءة.
guide-agent-remove = إزالة الدليل
guide-agent-remove-note = ستُزال تعليمات Coevon ومساراته المحلية مع الاحتفاظ بالخريطة وتعليماتك واتصالات MCP.
guide-agent-removed = حُدّثت الإعدادات. أعد تحميل أداة الذكاء الاصطناعي.
guide-agent-ready = نجح الاستعلام المحلي. افتح أداة الذكاء الاصطناعي مجددًا وراجع إعدادات المشروع.
guide-agent-probe = فشل التحقق المحلي. راجع Coevon والخريطة.
guide-agent-stale = تغيرت الخريطة أو النطاق المحفوظ. راجع الميزات القابلة للتعديل مجددًا.
guide-agent-no-hook = تتوفر قيود التعديل المباشر في Codex وClaude Code.

guide-topic-refund = الاسترداد
guide-topic-checkout = إتمام الطلب
guide-topic-login = تسجيل الدخول
guide-topic-payment = الدفع
guide-topic-email = البريد
guide-topic-order = الطلبات
guide-topic-cart = السلة
guide-topic-search = البحث
guide-topic-profile = الملف الشخصي
guide-topic-settings = الإعدادات
guide-topic-database = قاعدة البيانات

## Navigation
nav-explore = استكشاف
nav-work = العمل مع الوكلاء
nav-graph = الخريطة
nav-flow = التدفق
nav-modules = الواجهات
nav-todo = قائمة الأعمال
nav-changes = التغييرات
nav-tasks = المهام

## Title bar
title-decisions = بانتظارك
title-decisions-count = { $count ->
    [0] بانتظارك: لا شيء
    [one] بانتظارك: عنصر واحد
    [two] بانتظارك: عنصران
    [few] بانتظارك: { $count } عناصر
    [many] بانتظارك: { $count } عنصرًا
   *[other] بانتظارك: { $count } عنصر
}
title-business = متطلب جديد
title-open-project = فتح مشروع
title-switch-project = تبديل المشروع: { $name }

## More
menu-more = المزيد
menu-open-project = فتح مشروع…
menu-open-map = فتح ملف خريطة…
menu-reload = إعادة القراءة
menu-choose-repo = اختيار مستودع الكود…
menu-reveal = إظهار في مستكشف الملفات
menu-roles = الأدوار والنماذج
menu-agents = وكلاء مساحة العمل
menu-activity = الأسئلة واقتراحات الخريطة وتصنيف الدوال
menu-extensions = الإضافات
menu-strict = سير العمل الصارم: المتطلبات والإسناد والمراجعة بندًا بندًا
menu-appearance = المظهر
menu-theme-system = حسب إعداد النظام
menu-theme-light = فاتح
menu-theme-dark = داكن
menu-motion = الحركة
menu-motion-system = حسب إعداد الحركة في النظام
menu-motion-on = الحركة مفعّلة
menu-motion-reduced = تقليل الحركة
menu-language = اللغة · Language
menu-map-language = لغة الخريطة
menu-map-language-auto = استخدام لغة الواجهة
menu-language-system = حسب إعداد النظام
menu-keys = اختصارات لوحة المفاتيح

## Changes
changes-files = { $count ->
    [zero] لم يتغير أي ملف
    [one] تغيّر ملف واحد
    [two] تغيّر ملفان
    [few] تغيّرت { $count } ملفات
    [many] تغيّر { $count } ملفًا
   *[other] تغيّر { $count } ملف
}

## Background service
host-strict-off = سير العمل الصارم متوقف. شغّله من المزيد › الإضافات، ثم حاول مرة أخرى.
host-language-unknown = هذه اللغة غير متاحة، لذا تبقى الواجهة كما كانت.

## Tips
nav-graph-tip = الخريطة (Ctrl+1)
nav-flow-tip = التدفق (Ctrl+2)
nav-modules-tip = الواجهات (Ctrl+3)
nav-todo-tip = قائمة الأعمال (Ctrl+4)
nav-changes-tip = التغييرات التي لم تُودَع بعد، أيًّا كان صاحبها (Ctrl+5)
nav-tasks-tip = المهام (Ctrl+6)
title-decisions-tip = ما ينتظرك؛ اختر عنصرًا للانتقال إلى حيث يُعالَج (Ctrl+J)
title-business-tip = قل ما تحتاجه بلغة العمل واحصل أولًا على خطة لمراجعتها (Ctrl+N)
title-open-project-tip = فتح مشروع
title-project-tip = { $name }: الانتقال إلى مشروع آخر أو فتحه
title-pane = اللوحة الجانبية: التفاصيل والمحادثة
title-pane-tip = اللوحة الجانبية: التفاصيل والمحادثة (Ctrl+I)
title-search = البحث في الخطوات أو الواجهات أو الملفات أو الدوال
menu-open-project-tip = اختر مجلد الكود: تُفتح خريطته، أو تُرسم مسودة خريطة من الكود دون نموذج
menu-open-map-tip = عندما تُحفظ الخريطة خارج مجلد الكود
menu-choose-repo-tip = عندما لا تكون الخريطة في مستودع الكود، اختر المستودع الذي تنتمي إليه
menu-strict-tip = يضيف المهام والمتطلب الجديد؛ وتبقى الخريطة وقائمة الأعمال والتغييرات كما هي
menu-language-tip = لغة الواجهة؛ كلمات الخريطة ملك للمشروع وتبقى كما كُتبت

## Changes page
list-sep = ،{" "}
changes-title = التغييرات
changes-reading = قراءة الكود
changes-reading-said = بعد القراءة تظهر هنا تغييرات هذا المستودع غير المودَعة مرتبةً حسب الخطوات. المستودع الكبير يستغرق بضع عشرات من الثواني.
changes-unseen = لا يمكن عرض التغييرات الآن
drill-changes-incomplete = قد لا تظهر بعض التغييرات. سيعيد Coevon المحاولة تلقائيًا.
changes-none = لا تغييرات بعد
changes-none-said = عندما تغيّر أنت أو أي وكيل (Claude Code أو Codex أو Cursor…) الكود في هذا المستودع دون إيداعه، يظهر ذلك هنا خلال ثوانٍ وتُعلَّم الخطوة على الخريطة بأنها تغيّرت.
changes-sub = { $files ->
    [zero] لا ملفات متغيرة
    [one] ملف واحد تغيّر
    [two] ملفان تغيّرا
    [few] { $files } ملفات تغيّرت
    [many] { $files } ملفًا تغيّر
   *[other] { $files } ملف تغيّر
} · في { $steps ->
    [zero] { $steps } خطوات
    [one] خطوة واحدة
    [two] خطوتين
    [few] { $steps } خطوات
    [many] { $steps } خطوةً
   *[other] { $steps } خطوة
}
changes-sub-outside = {" "}· { $count ->
    [zero] { $count } ملفات
    [one] ملف واحد
    [two] ملفان
    [few] { $count } ملفات
    [many] { $count } ملفًا
   *[other] { $count } ملف
} خارج الخريطة
changes-pulled-said = { $files ->
    [zero] { $files } ملفات
    [one] ملف واحد
    [two] ملفان
    [few] { $files } ملفات
    [many] { $files } ملفًا
   *[other] { $files } ملف
} · في { $steps ->
    [zero] { $steps } خطوات
    [one] خطوة واحدة
    [two] خطوتين
    [few] { $steps } خطوات
    [many] { $steps } خطوةً
   *[other] { $steps } خطوة
}
changes-pulled-outside = {" "}· { $count } خارج الخريطة
changes-pulled = سُحب للتو
changes-seen = فهمت
changes-seen-tip = يزيل العلامات من الخريطة
changes-on-map = إظهار على الخريطة
changes-on-map-tip = تحديد هذه الخطوة على الخريطة
changes-last-order = آخر طلب: { $label }
changes-order-scope = يغطي { $files ->
    [zero] { $files } ملفات
    [one] ملفًا واحدًا
    [two] ملفين
    [few] { $files } ملفات
    [many] { $files } ملفًا
   *[other] { $files } ملف
}. نسخ الطلب التالي يحل محله.
changes-out-of-scope = { $count ->
    [zero] لم يتغير أي ملف خارج الطلب
    [one] تغيّر ملف واحد خارج الطلب
    [two] تغيّر ملفان خارج الطلب
    [few] تغيّرت { $count } ملفات خارج الطلب
    [many] تغيّر { $count } ملفًا خارج الطلب
   *[other] تغيّر { $count } ملف خارج الطلب
}
changes-out-of-scope-tip = الطلب يسمح للوكيل بتغيير الملفات المذكورة فيه فقط؛ راجع التغييرات التي خارجه على حدة.
changes-in-scope = كل التغييرات داخل الطلب
changes-no-function = تغيير خارج أي دالة
changes-lines = { $file } · الأسطر { $from }–{ $to }
changes-outside-order = خارج الطلب
changes-see-code = عرض الكود
changes-see-code-tip = الدخول إلى هذه الدالة لرؤية كودها ومن يستدعيها
changes-open-file = فتح الملف
changes-off-map = تغييرات خارج الخريطة
changes-off-map-said = تغيّرت هذه الملفات لكنها لا تنتمي إلى أي خطوة في الخريطة.
changes-check-problems = { $count ->
    [zero] لم يجد فحص الخريطة أي مشكلة
    [one] وجد فحص الخريطة مشكلة واحدة
    [two] وجد فحص الخريطة مشكلتين
    [few] وجد فحص الخريطة { $count } مشكلات
    [many] وجد فحص الخريطة { $count } مشكلةً
   *[other] وجد فحص الخريطة { $count } مشكلة
}
changes-check-said = غالبًا أُعيدت تسمية دالة أو نُقلت، فلم يعد موضعها على الخريطة موجودًا. سلّم هذا الطلب إلى وكيل؛ وتظهر تحديثات الخريطة التي يعيدها واحدًا تلو الآخر فوق الخريطة لتختار منها.
changes-copy-follow = نسخ طلب تحديث الخريطة
changes-copy-follow-tip = نسخ لوكيل: جعل الخريطة مطابقة للكود

## To-do
todo-tab = قائمة الأعمال
todo-history-tab = سجل التغييرات
todo-copy-selected = نسخ المحدد
todo-copy-selected-tip = نسخ العناصر المؤشَّر عليها (Ctrl+Shift+C)
todo-clear = مسح
todo-clear-tip = إزالة كل العناصر من القائمة
todo-strict-on = تشغيل سير العمل الصارم
todo-strict-on-tip = يُشغَّل ويُوقَف أيضًا من المزيد › الإضافات
todo-title = قائمة الأعمال
todo-strict-tasks = { $count ->
    [zero] ليس لهذا المشروع سجلات مهام من سير العمل الصارم.
    [one] لهذا المشروع سجل مهمة واحد من سير العمل الصارم.
    [two] لهذا المشروع سجلا مهمتين من سير العمل الصارم.
    [few] لهذا المشروع { $count } سجلات مهام من سير العمل الصارم.
    [many] لهذا المشروع { $count } سجلًا للمهام من سير العمل الصارم.
   *[other] لهذا المشروع { $count } سجل مهام من سير العمل الصارم.
}
todo-selected = { $selected } من { $total } محددة
todo-empty = قائمة الأعمال فارغة
todo-empty-said = حدّد خطوات على الخريطة واختر «إضافة إلى قائمة الأعمال»، أو أنشئ خطة في المحادثة ثم انقلها إلى هنا.
todo-go-graph = اختيار خطوات على الخريطة
todo-check-dispatch = إسناد { $item }
todo-check-select = تحديد { $item }
todo-place = العثور على { $item } في الخريطة
todo-place-tip = العثور في الخريطة
todo-not-on-map = هذا العنصر غير مرتبط بأي خطوة في الخريطة بعد.
todo-approved-change = تغيير معتمد للخريطة
todo-plan-item = عنصر من الخطة
todo-up = تحريك { $item } لأعلى
todo-down = تحريك { $item } لأسفل
todo-remove = إزالة { $item } من القائمة
todo-role-tip = الدور المسؤول هنا
todo-no-role = بلا دور
todo-no-role-tip = حدّد المسؤول قبل الإسناد
todo-places = { $count ->
    [zero] { $count } مواضع
    [one] موضع واحد
    [two] موضعان
    [few] { $count } مواضع
    [many] { $count } موضعًا
   *[other] { $count } موضع
}
todo-writes-map = يحدّث الخريطة
todo-keeps-map = لا يغيّر الخريطة
todo-fix-map = إصلاح الخريطة
todo-draw-map = رسم الخريطة
todo-map-only-tip = يغيّر ملف الخريطة فقط. عند الانتهاء يعود تحديثًا للخريطة لتراجعه، ولا يسري إلا بعد المراجعة
todo-steps = { $count ->
    [zero] { $count } خطوات
    [one] خطوة واحدة
    [two] خطوتان
    [few] { $count } خطوات
    [many] { $count } خطوةً
   *[other] { $count } خطوة
}
todo-note-placeholder = ما الخطأ الآن، وما الذي يجب أن يصير إليه
todo-note-name = ملاحظة التغيير لـ { $item }
todo-approved-fixed = هذا معتمد ولا يمكن إعادة كتابته هنا. لتغييره، قدّم اقتراحًا جديدًا.
todo-raw = عرض البيانات الخام
todo-files = الملفات التي يجوز تغييرها (أُضيف { $count })
todo-files-placeholder = ملفات أخرى، نسبةً إلى المستودع، ملف في كل سطر
todo-files-name = الملفات التي يجوز لـ { $item } تغييرها
todo-give = نسخ لوكيل
todo-give-tip = نسخ العناصر المؤشَّر عليها طلبًا واحدًا مع نطاقه (Ctrl+Shift+C)
todo-hand-over = تسليم إلى وكيل
todo-hand-over-said = تصبح العناصر المؤشَّر عليها طلبًا واحدًا مع نطاقه: لا يُغيَّر إلا الملفات المذكورة فيه. الصقه لوكيلك: يصلح Claude Code وCodex وCursor.
todo-pick-one = أشّر أولًا على عنصر واحد على الأقل.
todo-changes-show = أثناء عمل الوكيل تظهر الخطوات التي يغيّرها في صفحة التغييرات.
todo-dispatch = هذا الإسناد
todo-dispatch-empty = أشّر على العناصر المراد إسنادها؛ ويظهر هنا نصيب كل دور.
todo-review = المراجعة والإسناد
todo-preparing = جارٍ التحقق من نطاق المهمة…
todo-review-next = سترى بعد ذلك ملفات كل دور وما سيُرسَل. لا تُنشأ أشجار العمل (worktree) إلا بعد تأكيدك.
todo-give-own-tip = بلا إسناد: نسخ طلب واحد مع نطاقه لوكيلك الخاص (Ctrl+Shift+C)
todo-pick-first = أشّر أولًا في قائمة الأعمال على ما تريد نسخه.
todo-order-label = قائمة الأعمال، { $count ->
    [zero] { $count } عناصر
    [one] عنصر واحد
    [two] عنصران
    [few] { $count } عناصر
    [many] { $count } عنصرًا
   *[other] { $count } عنصر
}
todo-copied = { $count ->
    [zero] لم يُنسخ شيء.
    [one] نُسخ عنصر واحد.
    [two] نُسخ عنصران.
    [few] نُسخت { $count } عناصر.
    [many] نُسخ { $count } عنصرًا.
   *[other] نُسخ { $count } عنصر.
}
todo-copied-paste = { $count ->
    [zero] لم يُنسخ شيء.
    [one] نُسخ عنصر واحد؛ الصقه لوكيلك.
    [two] نُسخ عنصران؛ الصقهما لوكيلك.
    [few] نُسخت { $count } عناصر؛ الصقها لوكيلك.
    [many] نُسخ { $count } عنصرًا؛ الصقها لوكيلك.
   *[other] نُسخ { $count } عنصر؛ الصقها لوكيلك.
}
todo-remove-ask = إزالة { $item }؟
todo-remove-said = تُزال معه ملاحظته ونطاقه. لا يمكن التراجع عن ذلك.
todo-remove-do = إزالة
todo-clear-ask = مسح قائمة الأعمال؟
todo-clear-said = { $count ->
    [zero] لا شيء لإزالته.
    [one] سيُزال العنصر. لا يمكن التراجع عن ذلك.
    [two] سيُزال العنصران. لا يمكن التراجع عن ذلك.
    [few] ستُزال العناصر الـ { $count } كلها. لا يمكن التراجع عن ذلك.
    [many] ستُزال العناصر الـ { $count } كلها. لا يمكن التراجع عن ذلك.
   *[other] ستُزال العناصر الـ { $count } كلها. لا يمكن التراجع عن ذلك.
}
todo-history-empty = لا سجل تغييرات بعد
todo-history-empty-said = تظهر هنا حسب الوقت المهام المدموجة والتغييرات المسجلة يدويًا.
todo-more = المزيد
todo-qa =
    س: { $question }
    ج: { $answer }
todo-no-note = لا ملاحظة
todo-locate = العثور على { $id }

## Page header
header-stages-steps = { $stages ->
    [zero] { $stages } أقسام
    [one] قسم واحد
    [two] قسمان
    [few] { $stages } أقسام
    [many] { $stages } قسمًا
   *[other] { $stages } قسم
} · { $steps ->
    [zero] { $steps } خطوات
    [one] خطوة واحدة
    [two] خطوتان
    [few] { $steps } خطوات
    [many] { $steps } خطوةً
   *[other] { $steps } خطوة
}
header-modules = { $modules ->
    [zero] { $modules } واجهات
    [one] واجهة واحدة
    [two] واجهتان
    [few] { $modules } واجهات
    [many] { $modules } واجهةً
   *[other] { $modules } واجهة
} · { $links ->
    [zero] { $links } اتصالات
    [one] اتصال واحد
    [two] اتصالان
    [few] { $links } اتصالات
    [many] { $links } اتصالًا
   *[other] { $links } اتصال
}
header-graph-tip = المسار الرئيسي يمتد من اليسار إلى اليمين؛ وتقع كل واجهة تحت القسم الذي يستخدمها أكثر
header-flow-tip = بترتيب التنفيذ
header-all-edges = كل الاتصالات
header-all-edges-tip = رسم كل اتصال بين الخطوات والواجهات
header-requirements = حالة المتطلبات
header-requirements-tip = تعليم كل خطوة بحالة متطلبها: قيد التنفيذ، بانتظارك، لم ينجح، اكتمل
header-add-module = إضافة واجهة
header-add-module-name = إضافة وحدة واجهة

## Assembly tray
tray-empty = لا خطوات بعد: اختر إضافة إلى مشروع جديد… على خطوة من مستودع آخر
tray-count = { $steps ->
    [zero] { $steps } خطوات
    [one] خطوة واحدة
    [two] خطوتان
    [few] { $steps } خطوات
    [many] { $steps } خطوةً
   *[other] { $steps } خطوة
} · وصل منها { $landed }
tray-project = مشروع جديد «{ $name }»
tray-open = فتح
tray-open-tip = فتح خريطة المشروع الجديد
tray-next = التالية التي لم تصل: { $id }
tray-next-tip = الخطوة التي لم يصل كودها إلى المشروع الجديد بعد
tray-undo = تراجع
tray-undo-tip = التراجع عن آخر تغيير في التجميع (Ctrl+Z)
tray-redo = إعادة
tray-redo-tip = إعادة (Ctrl+Y)
tray-copy = نسخ طلب التجميع
tray-copy-tip = يذكر فقط الملفات والدوال التي تأخذها كل وحدة، لوكيلك
tray-name = صينية التجميع
tray-undone = تم التراجع: { $what }
tray-redone = أُعيد: { $what }

## Find in the repo group
library-empty-group = مجموعة المستودعات فارغة. أضف مستودعات أولًا من مجموعة المستودعات في قائمة المشروع.
library-placeholder = أسماء أو أوصاف أو أسماء دوال، بأي لغة
library-title = البحث في مجموعة المستودعات
library-compare = مقارنة
library-compare-tip = اختر من خطوتين إلى أربع للمقارنة في الحجم والواجهات والاختبارات والمستدعين وآخر تغيير
library-close = إغلاق
library-picked = { $count ->
    [zero] لم تُختر خطوات
    [one] اختيرت خطوة واحدة
    [two] اختيرت خطوتان
    [few] اختيرت { $count } خطوات
    [many] اختيرت { $count } خطوةً
   *[other] اختيرت { $count } خطوة
}
library-picked-max = ؛ أربع على الأكثر
library-picked-more = ؛ اختر واحدة أخرى للمقارنة
library-none = لم يُعثر على شيء. جرّب كلمات أخرى أو اسم دالة.
library-found = { $count ->
    [zero] لا نتائج
    [one] نتيجة واحدة
    [two] نتيجتان
    [few] { $count } نتائج
    [many] { $count } نتيجةً
   *[other] { $count } نتيجة
}
library-kind-stage = قسم
library-kind-step = خطوة
library-kind-module = واجهة
library-tick = مقارنة { $repo } { $id } { $title }
library-row-name = { $title }، { $where }
compare-size = الحجم
compare-size-said = { $files ->
    [zero] { $files } ملفات
    [one] ملف واحد
    [two] ملفان
    [few] { $files } ملفات
    [many] { $files } ملفًا
   *[other] { $files } ملف
} · { $functions ->
    [zero] { $functions } دوال
    [one] دالة واحدة
    [two] دالتان
    [few] { $functions } دوال
    [many] { $functions } دالةً
   *[other] { $functions } دالة
} · { $lines } سطرًا
compare-interfaces = الواجهات
compare-takes-from = تأخذ من
compare-tests = الاختبارات
compare-tests-said = { $count ->
    [zero] لا ملفات اختبار تذكرها
    [one] يذكرها ملف اختبار واحد
    [two] يذكرها ملفا اختبار
    [few] تذكرها { $count } ملفات اختبار
    [many] يذكرها { $count } ملفًا للاختبار
   *[other] يذكرها { $count } ملف اختبار
}
compare-no-tests = لم يُعثر على اختبارات
compare-callers = تُستدعى من
compare-callers-said = نحو { $count } موضع
compare-changed = آخر تغيير
compare-license = الترخيص
compare-no-license = لم يُعثر على ملف ترخيص
compare-share-alike = {" "}(يطلب مشاركة الأعمال المشتقة بالشروط نفسها)
compare-unknown-license = يوجد ملف ترخيص، لكن نوعه غير معروف
compare-open = فتح
compare-open-tip = فتح خريطة هذا المستودع مع تحديد هذه الخطوة
compare-open-name = فتح { $repo } { $id }
compare-title = جنبًا إلى جنب
compare-approximate = يُعثر على الاختبارات والمستدعين باسم الدالة، لذا الأعداد تقريبية؛ والأسطر تُعد في الملفات التي فيها كود الخطوة.

## Repo group
group-drop = إضافة إلى مجموعة المستودعات
group-cloning = جارٍ الاستنساخ…
group-checking = جارٍ البحث عن تحديثات…
group-pulling = جارٍ السحب…
group-not-here = غير موجود على هذا الحاسوب
group-dirty = فيه تغييرات غير مودَعة
group-diverged = لدى الطرفين إيداعات جديدة
group-behind = { $count ->
    [zero] متأخر بـ { $count } إيداعات
    [one] متأخر بإيداع واحد
    [two] متأخر بإيداعين
    [few] متأخر بـ { $count } إيداعات
    [many] متأخر بـ { $count } إيداعًا
   *[other] متأخر بـ { $count } إيداع
}
group-pulled = سُحبت إيداعات جديدة للتو
group-no-map = لا خريطة بعد
group-latest = محدَّث
group-system = خريطة النظام: مستودعات المجموعة معًا
group-system-tip = كل مستودع مجموعة؛ وتُستنتج الاتصالات بينها من الكود (واجهات الشبكة، الرسائل)؛ وما عُلِّم بـ«ربما» غير مؤكد
group-current = الحالي: { $name }
group-find = البحث في مجموعة المستودعات…
group-find-tip = مكتبة الوحدات: أقسام كل مستودع وخطواته وواجهاته، بالاسم أو الوصف أو اسم الدالة
group-manage = إدارة مجموعة المستودعات…
group-start = مجموعة المستودعات: عرض عدة مستودعات معًا…
group-missing-here = هذا المستودع غير موجود على هذا الحاسوب. استنسخه من عنوان Git الخاص به في مجموعة المستودعات.
group-added = أُضيف إلى مجموعة المستودعات: { $names }.
group-no-git = { $names }: لا يوجد مستودع Git هناك.
group-already = هذه المستودعات موجودة في المجموعة بالفعل.
group-add-folder = إضافة مجلد…
group-add-folder-tip = مستودع، أو مجلد يحوي عدة مستودعات؛ ويمكنك أيضًا سحب المجلدات إلى النافذة
group-clone = استنساخ من عنوان Git…
group-clone-tip = يُستنسخ بـ Git الخاص بك؛ لا تُحفظ أي حسابات أو رموز
group-check = البحث عن تحديثات
group-check-tip = سؤال المستودع البعيد لكل مستودع عن إيداعات جديدة؛ لا يتغير كودك
group-pull-all = سحب الكل
group-pull-all-tip = التقديم السريع فقط؛ تُترك المستودعات التي فيها تغييرات غير مودَعة أو إيداعات جديدة على الطرفين كما هي، مع ذكر السبب
group-hourly = التحقق كل ساعة
group-hourly-tip = سؤال كل مستودع بعيد في الخلفية عن إيداعات جديدة؛ لا يتغير كودك؛ ويظهر الجديد بجانب المستودع
group-save = حفظ كملف…
group-save-tip = الأسماء وعناوين Git فقط، بلا مسارات من هذا الحاسوب؛ ضعه في مستودع فريقك فيفتح الآخرون المجموعة نفسها
group-load = فتح ملف مجموعة مستودعات…
group-load-tip = مجموعة حفظها شخص آخر؛ تُذكر المستودعات الناقصة هنا لاستنساخها بنقرة واحدة
group-title = مجموعة المستودعات
group-close = إغلاق
group-said = عدة مستودعات معًا: لكل منها خريطته، والتبديل من قائمة المشروع (Ctrl+Shift+1 إلى 9). إخراج مستودع من المجموعة لا يحذف مجلده.
group-empty = مجموعة المستودعات فارغة. أضف مجلدًا أو استنسخ من عنوان Git.
group-row = { $name } ({ $short })
group-row-current = { $name } ({ $short }) · الحالي
group-open = فتح
group-open-tip = فتح خريطة هذا المستودع
group-pull = سحب
group-pull-tip = التقديم السريع فقط
group-fetch = استنساخ
group-fetch-tip = استنساخ من عنوان Git الخاص به إلى مجلد تختاره
group-fetch-name = استنساخ { $name }
group-remove = إزالة
group-remove-ask = إخراج { $name } من مجموعة المستودعات؟
group-remove-said = يُخرج من المجموعة فقط؛ ويبقى المجلد وكوده كما هما.
group-remove-tip = إخراجه من المجموعة؛ يبقى المجلد
group-open-name = فتح { $name }
group-pull-name = سحب { $name }
group-remove-name = إزالة { $name }
group-map-only = الخريطة فقط
group-map-only-name = { $name }: الخريطة فقط
group-map-only-tip = للمستودعات الكبيرة جدًا: عرض الخريطة دون قراءة الكود لتوفير الذاكرة؛ وتتوقف له صفحة التغييرات والدخول تحت الخريطة والاتصالات في خريطة النظام
group-url-placeholder = https://… أو git@…
group-url = عنوان Git
group-branch-placeholder = الفرع (اختياري)
group-branch = الفرع
group-clone-title = استنساخ من عنوان Git
group-clone-where = اختيار المكان…
group-cancel = إلغاء
group-clone-said = يُستنسخ بـ Git الخاص بك. لا تُحفظ أي حسابات أو رموز؛ ويطلب منك Git تسجيل الدخول عند الحاجة.
group-cloning-said = جارٍ استنساخ { $name }؛ سيظهر في مجموعة المستودعات عند الانتهاء.
group-file-name = repo-group
group-saved = تم الحفظ. ضعه في مستودع فريقك فيفتح الآخرون المجموعة نفسها.
group-still-missing = غير موجود على هذا الحاسوب بعد: { $names }. اختر استنساخ في القائمة.
group-all-here = كل مستودعات المجموعة موجودة على هذا الحاسوب.
group-drawing = جارٍ رسم خريطة النظام: قراءة خريطة كل مستودع وكوده للعثور على الاتصالات بينها…
group-not-drawn = لم تُرسم خريطة النظام.
group-drawn = خريطة النظام: { $repos ->
    [zero] { $repos } مستودعات
    [one] مستودع واحد
    [two] مستودعان
    [few] { $repos } مستودعات
    [many] { $repos } مستودعًا
   *[other] { $repos } مستودع
}، { $links ->
    [zero] { $links } اتصالات
    [one] اتصال واحد
    [two] اتصالان
    [few] { $links } اتصالات
    [many] { $links } اتصالًا
   *[other] { $links } اتصال
}
group-drawn-maybe = ، منها { $count } «ربما» فقط
group-drawn-lost = ؛ وتعذّر وضع { $count } على خطوة
group-drawn-unread = ؛ { $names } للخريطة فقط، لذا لم تُستنتج اتصالاته
group-drawn-end = .

## Putting a new project together
how-as-is = استخدام كما هو
how-rework = إعادة صياغة
how-reference = للمرجع فقط
assembly-need-group = أضف هذا المستودع أولًا إلى مجموعة المستودعات (قائمة المشروع › مجموعة المستودعات)؛ بعدها يمكن أن تدخل خطواته في مشروع جديد.
assembly-to-last = إضافة إلى آخر مشروع جديد: { $name }
assembly-to-new = إنشاء مشروع جديد…
assembly-name-placeholder = اسم المشروع الجديد (اختياري؛ وإلا فاسم المجلد)
assembly-name = اسم المشروع الجديد
assembly-add-title = إضافة { $steps } إلى مشروع جديد
assembly-add-do = إضافة
assembly-cancel = إلغاء
assembly-add-said = خريطة المشروع الجديد هي خطة التجميع: كل خطوة تسجّل المستودع والإيداع اللذين جاءت منهما؛ ثم قل كيف تُستخدم وما الذي يُضاف أو يُزال.
assembly-same-file = { $id } و{ $with } كلاهما يجلب { $file }: قبل الطلب، اختر إعادة التسمية أو الدمج أو الإبقاء على واحد
assembly-step-warning = { $id }: { $said }
assembly-added-warn = أُضيف إلى { $project }: { $steps }. انتبه: { $warnings }.
assembly-added = أُضيف إلى { $project }: { $steps }. افتحه لتحدد كيف يُستخدم كلٌّ منها وتنسخ طلب التجميع.
assembly-warning-sep = ؛{" "}
assembly-how = طريقة الاستخدام
assembly-add = للإضافة
assembly-remove = للإزالة
assembly-reading = جارٍ قراءة كود المستودع المصدر للعثور على الدوال التي يأخذها معه…
assembly-plan-title = كيف تُستخدم { $id } { $title }
assembly-save = حفظ
assembly-from = من { $step } في { $source }، الإيداع { $commit }.
assembly-functions = الدوال التي يأخذها معه
assembly-cannot = تعذّر الحساب الآن؛ يذكرها طلب التجميع كالمعتاد.
assembly-took = { $files ->
    [zero] { $files } ملفات
    [one] ملف واحد
    [two] ملفان
    [few] { $files } ملفات
    [many] { $files } ملفًا
   *[other] { $files } ملف
}، نحو { $lines } سطرًا
assembly-took-needs = ؛ ويستدعي أيضًا دوالًا من { $steps } في المصدر
assembly-took-end = . أزل التأشير عمّا سيُترك.
assembly-function = { $file }  { $name } (الأسطر { $from }–{ $to })
assembly-keep = أخذ { $name }
assembly-writing = جارٍ كتابة طلب التجميع: قراءة كود كل مستودع مصدر لمعرفة ما تأخذه كل وحدة…
assembly-source-files = { $name }: { $files }
assembly-source-more = { $name }: { $files } وغيرها ({ $count } ملف)
assembly-source-changed = تغيّر مستودع مصدر: { $said }. لا ينبغي أن تتغير المستودعات المصدر أثناء تجميع مشروع؛ تحقّق ممن غيّره.
assembly-copied = نُسخ طلب التجميع؛ الصقه لوكيلك. يجب ألا يقرأ إلا الملفات التي يذكرها الطلب.
assembly-order-label = طلب التجميع
assembly-not-written = لم يُكتب طلب التجميع.
assembly-copy = نسخ طلب التجميع
assembly-copy-tip = يذكر فقط الملفات والدوال التي تأخذها كل وحدة، لوكيلك

## Details pane
details-what-s-wrong-now = ما الخطأ الآن وما الذي يجب أن يصير إليه (يمكن تركه فارغًا وملؤه بعد النسخ)
details-notes = ملاحظات
details-how-change = كيفية التغيير
details-copy-change-order = نسخ طلب التغيير
details-copy-change-order-paste = نسخ طلب التغيير للصقه لوكيل (Ctrl+C)
details-add-do = إضافة إلى قائمة الأعمال
details-add-do-list-hand = إضافة إلى قائمة الأعمال لتسليمها لاحقًا إلى وكيل معًا (Ctrl+Enter)
details-preview-change-order = معاينة طلب التغيير
details-goals-pick-any = الأهداف (اختر ما تشاء)
details-write-change-order = كتابة طلب تغيير
details-properties = الخصائص
details-click-step-or-interface = انقر على خطوة أو واجهة لترى كودها وإلى أين يصل تغييرها.
details-how-do-i-select = كيف أحدد عدة عناصر؟
details-shift-click-select-run = Shift مع النقر لتحديد سلسلة؛ وCtrl مع النقر لإضافة عنصر في كل مرة.
details-text = : { $note }
details-interface-module = وحدة واجهة · { $group } · { $kind }
details-from = {" "}· من { $source }
details-enter-step = الدخول إلى هذه الخطوة
details-enter-interface = الدخول إلى هذه الواجهة
details-see-functions-in-step = عرض دوال هذه الخطوة وكيف تستدعي بعضها (أو انقر نقرًا مزدوجًا، أو اضغط Enter)
details-see-functions-use-or = عرض الدوال التي تستخدمها (أو انقر نقرًا مزدوجًا، أو اضغط Enter)
details-stage-reviewed = تمت مراجعة القسم { $id }
details-you-ve-looked-at = اطّلعت على تقسيم هذا القسم وخطواته؛ لم يعد معلَّمًا كمسودة
details-draft-worked-out-from = { $id } { $name } مسودة مستنتجة من الكود؛ لم يراجعها أحد بعد.
details-functions = الدوال
details-lines = { $file } · الأسطر { $line }–{ $end }
details-line = { $file } · السطر { $line }
details-back-map-with-selected = العودة إلى الخريطة مع تحديد { $id }
details-belongs = ينتمي إلى
details-function-isn-t-in = هذه الدالة ليست في أي خطوة من الخريطة.
details-agent-changing-function = وكيل يغيّر هذه الدالة.
details-function-has-changes-not = في هذه الدالة تغييرات غير مودَعة.
details-ask = سؤال
details-ask-about-function-step = السؤال عن هذه الدالة والخطوة التي هي فيها
details-copy-change-order-for = نسخ طلب تغيير لهذه الدالة للصقه لوكيلك
details-add-do-list-under = إضافة إلى قائمة الأعمال تحت الخطوة التي تنتمي إليها
details-open-in-vs-code = فتح في VS Code
details-code = كود { $str }
details-code-2 = الكود
details-only-first-200-lines = أول 200 سطر فقط؛ والباقي في VS Code.
details-none = لا شيء
details-no = لا { $label }
details-previous-step = الخطوة السابقة
details-next-step = الخطوة التالية
details-waiting-for-you = بانتظارك
details-text-2 = { $asks }
details-count = { $count ->
    [zero] { $count } مواضع للتحقق
    [one] موضع واحد للتحقق
    [two] موضعان للتحقق
    [few] { $count } مواضع للتحقق
    [many] { $count } موضعًا للتحقق
   *[other] { $count } موضع للتحقق
}
details-no-code-marked = لم يُحدَّد كود
details-text-3 = { $count }
details-found-automatically = عُثر عليه تلقائيًا: { $at }
details-written-in-map = مكتوب في الخريطة
details-conditions = الشروط
details-facts = { $facts ->
    [zero] { $facts } عناصر
    [one] عنصر واحد
    [two] عنصران
    [few] { $facts } عناصر
    [many] { $facts } عنصرًا
   *[other] { $facts } عنصر
}
details-agent-work = عمل الوكلاء
details-working = { $working ->
    [zero] { $working } مهام
    [one] مهمة واحدة
    [two] مهمتان
    [few] { $working } مهام
    [many] { $working } مهمةً
   *[other] { $working } مهمة
}
details-none-2 = لا شيء
details-acceptance-criteria = معايير القبول
details-not-written-yet = لم تُكتب بعد
details-total = { $total ->
    [zero] لا شيء مكتوب
    [one] مكتوب
    [two] الاثنان مكتوبان
    [few] الـ { $total } كلها مكتوبة
    [many] الـ { $total } كلها مكتوبة
   *[other] الـ { $total } كلها مكتوبة
}
details-written = كُتب { $written } من { $total }
details-history = السجل
details-count-2 = { $count ->
    [zero] { $count } إدخالات
    [one] إدخال واحد
    [two] إدخالان
    [few] { $count } إدخالات
    [many] { $count } إدخالًا
   *[other] { $count } إدخال
}
details-used-by = تستخدمها
details-no-steps = لا خطوات
details-settings = الإعدادات
details-run-evidence = أدلة التشغيل
details-evidence = { $evidence ->
    [zero] { $evidence } سجلات
    [one] سجل واحد
    [two] سجلان
    [few] { $evidence } سجلات
    [many] { $evidence } سجلًا
   *[other] { $evidence } سجل
}
details-taking-brings = أخذها يجلب معه
details-files = { $files ->
    [zero] { $files } ملفات
    [one] ملف واحد
    [two] ملفان
    [few] { $files } ملفات
    [many] { $files } ملفًا
   *[other] { $files } ملف
} · نحو { $lines ->
    [zero] { $lines } أسطر
    [one] سطر واحد
    [two] سطرين
    [few] { $lines } أسطر
    [many] { $lines } سطرًا
   *[other] { $lines } سطر
}
details-open-see = افتح لترى
details-reach = النطاق المتأثر
details-reaches-nothing-else = لا يصل إلى شيء آخر
details-reach-2 = { $reach ->
    [zero] { $reach } مواضع
    [one] موضع واحد
    [two] موضعان
    [few] { $reach } مواضع
    [many] { $reach } موضعًا
   *[other] { $reach } موضع
}
details-no-code-location-recorded = لم يُسجَّل موضع كود بعد.
details-working-out = جارٍ الحساب…
details-can-be-worked-out = يمكن الحساب بعد قراءة الكود؛ افتحه مرة أخرى بعد قليل.
details-files-2 = { $files ->
    [zero] { $files } ملفات
    [one] ملف واحد
    [two] ملفان
    [few] { $files } ملفات
    [many] { $files } ملفًا
   *[other] { $files } ملف
}، نحو { $lines ->
    [zero] { $lines } أسطر
    [one] سطر واحد
    [two] سطرين
    [few] { $lines } أسطر
    [many] { $lines } سطرًا
   *[other] { $lines } سطر
}، { $t ->
    [zero] { $t } دوال
    [one] دالة واحدة
    [two] دالتان
    [few] { $t } دوال
    [many] { $t } دالةً
   *[other] { $t } دالة
}
details-uses-outside = ؛ تستخدم { $outside ->
    [zero] { $outside } دوال مكتبة
    [one] دالة مكتبة واحدة
    [two] دالتي مكتبة
    [few] { $outside } دوال مكتبة
    [many] { $outside } دالةً من المكتبات
   *[other] { $outside } دالة مكتبة
}
details-also-needs-these-steps = ؛ وتحتاج أيضًا هذه الخطوات:{" "}
details-depends-on-no-other = ؛ لا تعتمد على أي خطوة أخرى.
details-can-t-be-worked = تعذّر الحساب الآن.
details-timing = التوقيت
details-state = الحالة
details-settings-2 = الإعدادات
details-records = السجلات
details-pins = الأطراف
details-interrupts = المقاطعات
details-priority = { $get }  الأولوية { $get2 }
details-no-step-uses-yet = لا تستخدمها أي خطوة بعد.
details-via = عبر
details-attached = المرتبط بها
details-requirements = المتطلبات ({ $count })
details-version = الإصدار { $version }
details-item-by-item-review = المراجعة بندًا بندًا { $passed }/{ $total }
details-n-r = 
    {""}{ $r ->
    [zero] لا مزيد
    [one] واحد آخر
    [two] اثنان آخران
    [few] { $r } أخرى
    [many] { $r } أخرى
   *[other] { $r } أخرى
}
details-acceptance-conditions = شروط القبول
details-not-dispatched-yet = لم يُسند بعد.
details-version-2 = الإصدار { $version } · { $titled }
details-task-dispatched-from-version = مهمة أُسندت من الإصدار { $version }
details-view-task = عرض المهمة
details-view-task-2 = عرض المهمة: { $name }، { $state }
details-open-questions = أسئلة مفتوحة ({ $count })
details-answer-sent = أُرسلت الإجابة
details-related-map-proposals-waiting = اقتراحات خريطة مرتبطة بانتظار الاعتماد ({ $count })
details-proposal-handled = عولج الاقتراح
details-code-changed-so-old = تغيّر الكود، فلم تعد النتيجة القديمة محدّثة ولا تُحسب نجاحًا؛ أعد تشغيل الاختبارات واستوردها ليعود الأحمر أو الأخضر.
details-some-bound-tests-failed = فشلت بعض الاختبارات المرتبطة أو انتهت بخطأ، لذا لا يُعد هذا ناجحًا.
details-all-bound-tests-pass = كل الاختبارات المرتبطة تنجح على الكود الحالي.
details-state-no-results-imported = الحالة: لم تُستورد نتائج للاختبارات المرتبطة بعد.
details-review = المراجعة { $result }: { $checkLabel } · { $reason }
details-claimed-agent-says = تولّاه (بحسب الوكيل):{" "}
details-latest-progress-agent-says = آخر تقدّم (بحسب الوكيل):{" "}
details-code-changed-so-old-2 = تغيّر الكود، فلا تُحسب النتيجة القديمة نجاحًا؛ أعد تشغيل الاختبارات واستوردها ليعود الأحمر أو الأخضر.
details-no-results-imported-yet = لم تُستورد نتائج للاختبارات المرتبطة بعد.
details-latest-review = آخر مراجعة
details-no-agent-says-s = لا يقول أي وكيل إنه يعمل على هذه الخطوة.
details-past-decisions = قرارات سابقة ({ $count })
details-q = س:{" "}
details-options = الخيارات:{" "}
details-text-4 = ج:{" "}
details-your-note = ملاحظتك
details-question = سؤال
details-asked = سأل { $provider }
details-asked-in-task = سُئل في المهمة «{ $named }»
details-asked-in-task-2 = سُئل في مهمة
details-also-on = وأيضًا على { $join }
details-how-are-these-criteria = كيف تُستخدم هذه المعايير؟
details-they-re-written-on = تُكتب على هذه الخطوة وتُحفظ مع الخريطة. عند المراجعة يُحكم على كل معيار بأنه نجح أو لم ينجح أو تعذّر الحكم؛ والخطوة التي بلا معايير تُراجَع وفق معيار التسليم العام.
details-save-acceptance-criteria = حفظ معايير القبول
details-there-are-changes-not = توجد تغييرات لم تُكتب في الخريطة بعد.
details-map-changed-or-step = تغيّرت الخريطة أو لم تعد هذه الخطوة فيها، فلم يُحفظ شيء. ما ملأته لا يزال هنا.
details-writing-map = جارٍ الكتابة في الخريطة…
details-written-map-stays-after = كُتب في الخريطة؛ ويبقى بعد إعادة الفتح.
details-not-saved-what-you = لم يُحفظ؛ ما ملأته لا يزال هنا:{" "}
details-reload-press-save =
    {""}
    أعد قراءة الخريطة (F5) واضغط حفظ مرة أخرى.
details-no-tests-bound-yet = لا اختبارات مرتبطة بعد. اربط حالات اختبار من تقرير JUnit لتظهر النتائج المستوردة على كل خطوة بالأحمر أو الأخضر أو بعلامة «غير محدّث».
details-count-3 = { $count ->
    [zero] لا حالات اختبار مرتبطة
    [one] حالة اختبار واحدة مرتبطة
    [two] حالتا اختبار مرتبطتان
    [few] { $count } حالات اختبار مرتبطة
    [many] { $count } حالةَ اختبار مرتبطة
   *[other] { $count } حالة اختبار مرتبطة
}: أحمر إن فشلت أي حالة، وأخضر إن نجحت كلها؛ وبعد تغيّر الكود تُعلَّم النتائج القديمة بأنها غير محدّثة ولا تُحسب نجاحًا.
details-bound-tests-one-per = الاختبارات المرتبطة (واحد في كل سطر، بصيغة classname::name من JUnit)
details-save-bindings = حفظ الروابط
details-import-test-results = استيراد نتائج الاختبارات
details-junit-xml-file-in = ملف JUnit XML في مساحة العمل، مثل build/test-results.xml
details-import = استيراد
details-written-map = كُتب في الخريطة.
details-importing = جارٍ الاستيراد…
details-imported-refreshing-red-green = تم الاستيراد؛ جارٍ تحديث الأحمر والأخضر على الخريطة.
details-not-imported = لم يُستورد:{" "}
details-saved-with-time-was = يُحفظ بوقت إرفاقه ويُعرض كما هو.
details-open-code = فتح الكود { $a }
details-open = فتح { $fullPath }
details-copy-code-location = نسخ موضع الكود { $a }
details-code-location-copied = نُسخ موضع الكود
details-copy-code-location-2 = نسخ موضع الكود
details-anchors = { $anchors ->
    [zero] لا مزيد
    [one] واحد آخر
    [two] اثنان آخران
    [few] { $anchors } أخرى
    [many] { $anchors } أخرى
   *[other] { $anchors } أخرى
}
details-count-4 = { $count ->
    [zero] { $count } عناصر
    [one] عنصر واحد
    [two] عنصران
    [few] { $count } عناصر
    [many] { $count } عنصرًا
   *[other] { $count } عنصر
} · { $join }
details-one-continuous-run = {" "}· سلسلة متصلة
details-code-count = الكود ({ $count ->
    [zero] { $count } ملفات
    [one] ملف واحد
    [two] ملفان
    [few] { $count } ملفات
    [many] { $count } ملفًا
   *[other] { $count } ملف
})
details-trace-along-data-control = التتبع على طول البيانات وتدفق التحكم
details-text-5 = { $text } { $n }
details-trace-n = تتبع { $text }، { $n ->
    [zero] { $n } مواضع
    [one] موضع واحد
    [two] موضعان
    [few] { $n } مواضع
    [many] { $n } موضعًا
   *[other] { $n } موضع
}
details-what-changing-would-reach = إلى أين يصل تغيير هذا (D)
details-what-depends-on-u = على ماذا يعتمد هذا (U)
details-downstream = باتجاه المصب
details-upstream = باتجاه المنبع
details-level = المستوى { $key }: { $join }{ $ids }
details-in-all = ، { $count } إجمالًا

## Map data
mapdata-model = ، النموذج { $modelText }.
mapdata-claude-code-sends-list = يرسل Claude Code القائمة ومحتوى المشروع الذي يحتاجه إلى Anthropic عبر Proxy Guard
mapdata-claude-code-sends-list-unix = يرسل Claude Code القائمة ومحتوى المشروع الذي يحتاجه إلى Anthropic
mapdata-gemini-agy-sends-list = يرسل Gemini (agy) القائمة ومحتوى المشروع الذي يحتاجه إلى Google (دون المرور بـ Claude Proxy Guard)
mapdata-gemini-agy-sends-list-unix = يرسل Gemini (agy) القائمة ومحتوى المشروع الذي يحتاجه إلى Google
mapdata-codex-sends-list-project = يرسل Codex القائمة ومحتوى المشروع الذي يحتاجه إلى OpenAI
mapdata-runs-list = ينفّذ { $displayName } القائمة
mapdata-claude-code-sends-plan = يرسل Claude Code الخطة ومحتوى المشروع الذي يحتاجه إلى Anthropic عبر Proxy Guard
mapdata-claude-code-sends-plan-unix = يرسل Claude Code الخطة ومحتوى المشروع الذي يحتاجه إلى Anthropic
mapdata-gemini-agy-sends-plan = يرسل Gemini (agy) الخطة ومحتوى المشروع الذي يحتاجه إلى Google (دون المرور بـ Claude Proxy Guard)
mapdata-gemini-agy-sends-plan-unix = يرسل Gemini (agy) الخطة ومحتوى المشروع الذي يحتاجه إلى Google
mapdata-codex-sends-plan-project = يرسل Codex الخطة ومحتوى المشروع الذي يحتاجه إلى OpenAI
mapdata-carries-out-plan = ينفّذ { $displayName } الخطة
mapdata-text = { $label } ({ $agentName })
mapdata-map-empty = الخريطة فارغة

## Change orders: how to change, and what for
action-optimize = تحسين هذا الجزء
action-change = تغيير طريقة عمله
action-before = إضافة خطوة قبله
action-after = إضافة خطوة بعده
action-config = تغيير إعدادات الواجهة
action-remove = إزالة
action-ask = السؤال أولًا
goal-accurate = أدق
goal-faster = أسرع
goal-cheaper = أرخص
goal-steadier = أثبت
goal-lighter = أخف على الموارد
goal-maintainable = أسهل في الصيانة

## Tasks
tasks-read-tasks-again = إعادة قراءة المهام
tasks-phases = المراحل
tasks-you = أنت
tasks-pick-task = اختر مهمة
tasks-task-s-progress-its = يظهر هنا تقدّم المهمة وأدلتها وما عليك أن تقرره.
tasks-no-tasks-yet = لا مهام بعد
tasks-in-do-list-tick = في قائمة الأعمال، أشّر على عناصر واختر «المراجعة والإسناد». بعد تأكيدك تظهر المهمة هنا.
tasks-open-do-list = فتح قائمة الأعمال
tasks-couldn-t-read-tasks = تعذّرت قراءة المهام: { $error }
tasks-project-has-no-tasks = لا مهام لهذا المشروع بعد.
tasks-text = { $count ->
    [zero] { $count } مهام
    [one] مهمة واحدة
    [two] مهمتان
    [few] { $count } مهام
    [many] { $count } مهمةً
   *[other] { $count } مهمة
}
tasks-waiting-for-you = بانتظارك ({ $count })
tasks-in-progress = قيد التنفيذ
tasks-waiting-for-you-2 = بانتظارك
tasks-finished = منتهية
tasks-older-task = مهمة قديمة
tasks-record-only = للاطلاع فقط
tasks-requirement = المتطلب: { $goal }{ $wanted }
tasks-round = الجولة { $n }
tasks-text-2 = { $title } ({ $more ->
    [zero] لا مزيد
    [one] واحدة أخرى
    [two] اثنتان أخريان
    [few] { $more } أخرى
    [many] { $more } أخرى
   *[other] { $more } أخرى
})
tasks-text-3 = { $id } { $card }{ $origin }
tasks-waiting-for-you-3 = ، بانتظارك: { $title }
tasks-text-4 = ، { $more ->
    [zero] لا مزيد
    [one] واحدة أخرى
    [two] اثنتان أخريان
    [few] { $more } أخرى
    [many] { $more } أخرى
   *[other] { $more } أخرى
}
tasks-back-task-list = العودة إلى قائمة المهام
tasks-round-2 = الجولة { $attempt }
tasks-open-task-worktree-in = فتح شجرة عمل المهمة (worktree) في VS Code
tasks-open-in-file-explorer = فتح في مستكشف الملفات
tasks-worktree-folder-no-longer = مجلد شجرة العمل لم يعد موجودًا.
tasks-copy-worktree-path = نسخ مسار شجرة العمل
tasks-worktree-path-copied = نُسخ مسار شجرة العمل
tasks-task-questions-map-proposals = أسئلة المهمة واقتراحات الخريطة وتصنيف الدوال
tasks-hand-over-phase = تسليم المرحلة…
tasks-send-back-start-new = إعادة وبدء جولة جديدة…
tasks-copy-task-summary = نسخ ملخص المهمة
tasks-external-tracker-reference = مرجع في متتبع خارجي…
tasks-past-task-records = سجلات المهام السابقة
tasks-more-task-actions = إجراءات أخرى للمهمة
tasks-from-requirement-version = من متطلب · الإصدار { $version }
tasks-task-does = هذه المهمة تنفّذ:{" "}
tasks-older-task-2 = هذه مهمة قديمة
tasks-you-can-see-its = يمكنك رؤية سجلها وتغييراتها الحالية، لكن لا يمكن مواصلتها من هنا.
tasks-now = الآن
tasks-no-new-action-yet = لا إجراء جديد بعد
tasks-step-quick-runs-end = هذه الخطوة سريعة وتعمل حتى النهاية؛ لا يمكن إيقافها في منتصفها.
tasks-what-do-now = ما يجب فعله الآن
tasks-who-s-next-which = هنا مكتوب على من الدور وأي زر يُضغط. كل خطوة تنتظر موافقتك.
tasks-stopping = جارٍ الإيقاف…
tasks-stop-keep-worktree = الإيقاف مع الإبقاء على شجرة العمل
tasks-check-unfinished-runs = التحقق من عمليات التشغيل غير المكتملة
tasks-start-new-round = بدء جولة جديدة…
tasks-review-what-will-be = مراجعة ما سيُدمج
tasks-revert-merge = التراجع عن هذا الدمج…
tasks-first-prepares-revert-commit = يُعدّ أولًا إيداع تراجع لتراجعه؛ ولا يتغير الفرع الهدف إلا بعد تأكيدك
tasks-go = الانتقال إلى { $next }
tasks-start = بدء { $provider }
tasks-start-independent-review = بدء المراجعة المستقلة
tasks-review-by-hand = المراجعة يدويًا
tasks-review-by-hand-2 = مراجعتها يدويًا
tasks-phase-s-usage = استهلاك هذه المرحلة: { $text }
tasks-review-you = المراجعة: أنت
tasks-review = المراجعة: { $job } ({ $checker })
tasks-review-2 = المراجعة: { $checker }
tasks-phase = المرحلة { $role } { $state }، { $duty }
tasks-text-5 = { $role }: { $duty }
tasks-changed-files = الملفات المتغيرة
tasks-no-changes = لا تغييرات
tasks-text-6 = { $n ->
    [zero] { $n } ملفات
    [one] ملف واحد
    [two] ملفان
    [few] { $n } ملفات
    [many] { $n } ملفًا
   *[other] { $n } ملف
}
tasks-none-out-bounds = { $files }، لا شيء خارج النطاق
tasks-some-out-bounds = { $files }، بعضها خارج النطاق
tasks-running = قيد التشغيل
tasks-not-yet = ليس بعد
tasks-passed = ناجح
tasks-sent-back = أُعيد
tasks-waiting-for-your-review = بانتظار مراجعتك
tasks-not-reviewed-yet = لم تُراجَع بعد
tasks-progress = التقدّم
tasks-check = التحقق
tasks-setup = الإعداد
tasks-activity = النشاط
tasks-no-records-yet = لا سجلات بعد
tasks-pages = { $pages } صفحات
tasks-text-7 = { $log ->
    [zero] { $log } إدخالات
    [one] إدخال واحد
    [two] إدخالان
    [few] { $log } إدخالات
    [many] { $log } إدخالًا
   *[other] { $log } إدخال
}
tasks-delivery-note = مذكرة التسليم
tasks-delivered = سُلِّم
tasks-not-delivered-yet = لم يُسلَّم بعد
tasks-review-evidence = أدلة المراجعة
tasks-red-lines = الخطوط الحمراء
tasks-text-8 = { $total ->
    [zero] لا شيء
    [one] ناجح
    [two] الاثنان ناجحان
    [few] الـ { $total } كلها ناجحة
    [many] الـ { $total } كلها ناجحة
   *[other] الـ { $total } كلها ناجحة
}
tasks-passed-2 = نجح { $passed } من { $total }
tasks-check-failed = فشل التحقق
tasks-checking = جارٍ التحقق
tasks-not-checked-yet = لم يُتحقق بعد
tasks-required-tests = الاختبارات المطلوبة
tasks-text-9 = { $count ->
    [zero] { $count } اختبارات
    [one] اختبار واحد
    [two] اختباران
    [few] { $count } اختبارات
    [many] { $count } اختبارًا
   *[other] { $count } اختبار
}
tasks-item-by-item-review = المراجعة بندًا بندًا
tasks-steps-compared = مقارنة الخطوات
tasks-not-compared-yet = لم تُقارَن بعد
tasks-comparing = جارٍ المقارنة
tasks-outside-plan = { $count ->
    [zero] { $count } خطوات
    [one] خطوة واحدة
    [two] خطوتان
    [few] { $count } خطوات
    [many] { $count } خطوةً
   *[other] { $count } خطوة
} خارج الخطة
tasks-all-within-plan = كلها داخل الخطة
tasks-frozen-settings = الإعدادات المجمّدة
tasks-set-at-dispatch-they = حُدّدت عند الإسناد؛ لا تتغير
tasks-not-passed = لم ينجح
tasks-not-relevant-phase = لا علاقة له بهذه المرحلة
tasks-can-t-be-verified = يتعذّر التحقق منه
tasks-no-verdict-yet = لا حكم بعد
tasks-needs-reason-at-sign = يحتاج سببًا عند الاعتماد
tasks-reason-written = كُتب السبب
tasks-verdict-missing = الحكم ناقص
tasks-text-10 = { $count ->
    [zero] لا شيء
    [one] تم التحقق
    [two] تم التحقق من الاثنين
    [few] تم التحقق من الـ { $count } كلها
    [many] تم التحقق من الـ { $count } كلها
   *[other] تم التحقق من الـ { $count } كلها
}
tasks-checked = تم التحقق من { $done } من { $count }
tasks-task-has-no-item = لا مراجعة بندًا بندًا لهذه المهمة: جاءت من عنصر في قائمة الأعمال كُتب يدويًا، أو من خطة تقنية، أو من إصدار سابق للتحديث. الاعتماد ينظر فقط إلى حكم المراجعة في كل مرحلة.
tasks-when-does-item-pass = متى ينجح البند؟
tasks-item-passes-when-at = ينجح البند عندما تحكم مرحلة واحدة على الأقل بنجاحه ولا تحكم أي مرحلة بعدم نجاحه. إذا حكمت كل المراحل بأنه لا علاقة له بها أو تعذّر عليها التحقق منه، فالاعتماد يحتاج سببًا مكتوبًا.
tasks-item = البند { $key }
tasks-no-phase-has-given = لم تُصدر أي مرحلة حكمًا بعد.
tasks-text-11 = { $role }: { $verdictLabel }{ $v }
tasks-after-delivery-compares-steps = بعد التسليم يقارن هذا بين الخطوات التي نوت الخطة تغييرها والخطوات التي تغيّرت فعلًا.
tasks-comparing-steps-actually-changed = جارٍ مقارنة الخطوات التي تغيّرت فعلًا…
tasks-find-step-on-map = العثور على هذه الخطوة في الخريطة
tasks-none = لا شيء.
tasks-clear-marks-on-map = مسح العلامات من الخريطة
tasks-see-these-steps-on = رؤية هذه الخطوات على الخريطة
tasks-what-if-steps-outside = ماذا لو تغيّرت خطوات خارج الخطة؟
tasks-steps-changed-outside-plan = الخطوات التي تغيّرت خارج الخطة مجرد تنبيه ولا توقف الاعتماد؛ أما تغيير ملفات لا ينبغي تغييرها فيظل يُحسب على الخطوط الحمراء.
tasks-item-2 = البند { $key }: { $text }
tasks-why-item-can-be = لماذا يمكن اعتماد هذا البند دون تحقق
tasks-these-items-weren-t = لم يُتحقق من هذه البنود؛ والاعتماد يحتاج سببًا
tasks-write-reason-sign-off = كتابة السبب والاعتماد
tasks-every-phase-judged-not = حكمت كل المراحل بأنه لا علاقة له بها أو تعذّر عليها التحقق منه. الاعتماد يحتاج سببًا مكتوبًا يُسجَّل في سجل المهمة.
tasks-latest = الأحدث
tasks-newer = أحدث
tasks-older = أقدم
tasks-earliest = الأقدم
tasks-page = الصفحة { $page } من { $pages }
tasks-waiting-for-first-action = بانتظار أول سجل إجراء
tasks-text-12 = 
    {""}{ $moreFiles ->
    [zero] لا ملفات أخرى
    [one] ملف آخر
    [two] ملفان آخران
    [few] { $moreFiles } ملفات أخرى
    [many] { $moreFiles } ملفًا آخر
   *[other] { $moreFiles } ملف آخر
}
tasks-see-raw-data = عرض البيانات الخام { $facts }
tasks-only-first-2-000 = تُعرض أول 2000 حرف فقط.
tasks-read-worktree-changes = قراءة تغييرات شجرة العمل
tasks-see-phase-s-changes = عرض تغييرات المرحلة
tasks-files-phase-delivered = الملفات التي سلّمتها هذه المرحلة
tasks-changes-are-read-once = تُقرأ التغييرات بعد انتهاء التشغيل.
tasks-reading-actual-changes-since = جارٍ قراءة التغييرات الفعلية منذ الإسناد…
tasks-no-changes-2 = لا تغييرات.
tasks-text-13 = { $changes ->
    [zero] لا ملفات أخرى
    [one] ملف آخر
    [two] ملفان آخران
    [few] { $changes } ملفات أخرى
    [many] { $changes } ملفًا آخر
   *[other] { $changes } ملف آخر
}
tasks-phase-hasn-t-delivered = لم تسلّم هذه المرحلة بعد.
tasks-text-14 = { $count ->
    [zero] { $count } ملفات متغيرة
    [one] ملف متغير واحد
    [two] ملفان متغيران
    [few] { $count } ملفات متغيرة
    [many] { $count } ملفًا متغيرًا
   *[other] { $count } ملف متغير
}
tasks-passed-3 = ناجحة
tasks-sent-back-2 = أُعيدت
tasks-round-3 = { $who } · الجولة { $attempt }
tasks-phase-hasn-t-been = لم تُراجَع هذه المرحلة بعد.
tasks-reason-for-passing-or = سبب القبول أو الإعادة
tasks-say-what-you-checked = قل ما الذي تحققت منه، أو ما الذي يجب أن يتغير
tasks-i-ve-checked-under = تحققت من { $t ->
    [zero] الملفات
    [one] الملف
    [two] الملفين
    [few] الملفات الـ { $t }
    [many] الملفات الـ { $t }
   *[other] الملفات الـ { $t }
} في «الملفات المتغيرة»
tasks-choose-verdict = اختر حكمًا
tasks-verdict-for-item = الحكم على البند { $key }
tasks-basis-what-you-looked = الأساس: ما الذي نظرت إليه وكيف حكمت
tasks-basis-for-item = أساس الحكم على البند { $key }
tasks-mark-rest-as-passed = تعليم البقية ناجحة بالسبب أعلاه
tasks-pass-by-hand = القبول يدويًا
tasks-send-back-by-hand = الإعادة يدويًا
tasks-read-worktree-changes-first = اقرأ تغييرات شجرة العمل أولًا. المراجعة اليدوية لا تُحسب إلا لما رأيته.
tasks-check-changes-first-then = تحقق من التغييرات أولًا، ثم أشّر على المربع أعلاه.
tasks-every-acceptance-condition-needs = كل شرط قبول يحتاج حكمًا وأساسًا.
tasks-fill-in-reason-first = املأ السبب أولًا.
tasks-one-item-was-judged = حُكم على بند بأنه لم ينجح، لذا لا يمكن إلا إعادة هذه المرحلة.
tasks-checking-task-s-evidence = جارٍ التحقق من أدلة المهمة…
tasks-red-lines-are-checked = تُفحص الخطوط الحمراء بعد انتهاء هذه الخطوة.
tasks-no-required-tests-were = لم تُحدَّد اختبارات مطلوبة عند الإسناد.
tasks-tests-can-be-seen = يمكن رؤية الاختبارات وتشغيلها بعد انتهاء هذه الخطوة.
tasks-couldn-t-read-test = تعذّرت قراءة نتائج الاختبارات.
tasks-reading-test-results = جارٍ قراءة نتائج الاختبارات…
tasks-exit-code = رمز الخروج { $code }
tasks-report = التقرير { $getFileName }
tasks-archmap-s-own-map = هذا فحص الخريطة الخاص بـ Coevon؛ يعمل تلقائيًا عند المراجعة دون أمر يُملأ.
tasks-saved-command-contains-credentials = الأمر المحفوظ يتضمن بيانات اعتماد، لذا لا يُعرض هنا. يمكنك تشغيل الأمر الأصلي، أو كتابة أمر جديد كامل ليحل محله.
tasks-program = البرنامج
tasks-for-example-python = مثلًا: python
tasks-arguments = الوسائط
tasks-for-example-m-pytest = مثلًا: -m pytest -q
tasks-time-limit-in-seconds = المدة القصوى بالثواني
tasks-program-2 = البرنامج ({ $name })
tasks-arguments-2 = الوسائط ({ $name })
tasks-time-limit-in-seconds-2 = المدة القصوى بالثواني ({ $name })
tasks-save-run = حفظ وتشغيل
tasks-enter-program-s-name = أدخل اسم البرنامج أو مساره الكامل.
tasks-can-t-find-program = تعذّر العثور على البرنامج «{ $name }». اكتب مساره الكامل، أو ثبّته أولًا.
tasks-arguments-have-unmatched-quote = في الوسائط علامة اقتباس غير مغلقة؛ راجعها.
tasks-at-most-512-arguments = 512 وسيطًا على الأكثر، دون وسيط طويل جدًا أو فيه حرف فارغ.
tasks-run-again = التشغيل مرة أخرى
tasks-tests-can-only-run = لا تشغّل الاختبارات مباشرةً إلا برامج ‎.exe. لسكربت ‎.cmd مثل npm، اكتب node برنامجًا والسكربت الذي يشغّله وسيطًا.
tasks-program-must-be-inside = يجب أن يكون البرنامج داخل مجلد المشروع، أو أن يُكتب بمساره الكامل.
tasks-text-15 = { $provider } · { $reviewModel } · { $s }
tasks-role = الدور
tasks-implementation = التنفيذ
tasks-text-16 = { $provider } · { $model } · { $s }
tasks-review-3 = المراجعة
tasks-delivered-first = يُسلَّم أولًا
tasks-allowed-files = الملفات المسموح بها
tasks-frozen-at-dispatch-they = جُمّدت عند الإسناد؛ ولا تتغير أثناء التشغيل.
tasks-see-frozen-prompt-settings = عرض الموجّه والإعدادات المجمّدة
tasks-update-note = ملاحظة التحديث
tasks-commit-message = رسالة الإيداع
tasks-apply-map-update = تطبيق تحديث الخريطة
tasks-apply-confirmed-map-update = تطبيق تحديث الخريطة المؤكَّد
tasks-commit-merge-update-external = إيداع الدمج وتحديث الخريطة الخارجية
tasks-commit-fast-forward-merge = الإيداع والدمج بالتقديم السريع
tasks-confirm-commit-fast-forward = تأكيد الإيداع والدمج بالتقديم السريع
tasks-fill-in-message-first = املأ الرسالة أولًا.
tasks-target-branch = الفرع الهدف { $target }
tasks-merges-only-what-was = يدمج ما رُوجع فقط
tasks-applies-only-confirmed-map = يطبّق تحديث الخريطة المؤكَّد فقط
tasks-text-17 = { $count ->
    [zero] { $count } ملفات متغيرة
    [one] ملف متغير واحد
    [two] ملفان متغيران
    [few] { $count } ملفات متغيرة
    [many] { $count } ملفًا متغيرًا
   *[other] { $count } ملف متغير
}
tasks-external-map-updated-too = تُحدَّث الخريطة الخارجية أيضًا
tasks-external-map = الخريطة الخارجية
tasks-original-backed-up-task = يُحفظ الأصل أولًا نسخةً احتياطية في مجلد المهمة.
tasks-see-map-changes = عرض تغييرات الخريطة
tasks-cancel-merge = إلغاء الدمج
tasks-revert-merge-2 = التراجع عن هذا الدمج
tasks-can-t-revert-now = لا يمكن التراجع الآن
tasks-text-18 = { $when }  { $subject }
tasks-these-files-were-changed = تغيّرت هذه الملفات مرة أخرى بعد الدمج. عالج تلك التغييرات أولًا، ثم تراجع.
tasks-changes-target-branch = يغيّر الفرع الهدف
tasks-revert-commit-added-on = يُضاف إيداع تراجع على الفرع الهدف يعيد الملفات أدناه إلى ما كانت عليه قبل الدمج. لا تُمس التغييرات غير المودَعة في مساحة العمل.
tasks-merge-put-back-before = يُعاد الدمج إلى ما قبل حدوثه. لا تُمس التغييرات غير المودَعة في مساحة العمل.
tasks-put-back = { $count ->
    [zero] لا ملفات تُعاد
    [one] يُعاد ملف واحد
    [two] يُعاد ملفان
    [few] تُعاد { $count } ملفات
    [many] يُعاد { $count } ملفًا
   *[other] يُعاد { $count } ملف
}
tasks-external-map-also-goes = تعود الخريطة الخارجية أيضًا إلى نسختها قبل الدمج؛ ويُحفظ الملف الحالي جانبًا أولًا.
tasks-revert-commit-will-say = سيقول إيداع التراجع:{" "}
tasks-revert-commit-ordinary-commit = إيداع التراجع إيداع عادي. وإن احتجت لاحقًا، يمكن لـ Git التراجع عنه بدوره.
tasks-why-you-re-reverting = سبب التراجع (يُسجَّل في سجل المهمة)
tasks-for-example-after-release = مثلًا: بعد الإصدار، كانت صفحة الاسترداد تعرض شيئًا خاطئًا
tasks-why-you-re-reverting-2 = سبب التراجع
tasks-confirm-reverting-merge = تأكيد التراجع عن هذا الدمج
tasks-merge-was-reverted = تم التراجع عن هذا الدمج
tasks-write-why-you-re = اكتب سبب التراجع أولًا.
tasks-usage = الاستهلاك: { $line }
tasks-why-start-new-round = لماذا تبدأ جولة جديدة
tasks-say-what-needs-change = قل ما الذي يجب أن يتغير. يذهب هذا إلى وكيل الجولة التالية.
tasks-send-back-start-new-2 = الإعادة وبدء جولة جديدة
tasks-new-round = جولة جديدة
tasks-worktree-its-changes-are = تُحفظ شجرة العمل وتغييراتها. يبقى تسليم الجولة السابقة ومراجعتها سجلًا فقط؛ ويجب التسليم والمراجعة من جديد.
tasks-limits-for-new-round = حدود الجولة الجديدة: اتركها لإبقائها، وغيّرها لوضع حدود جديدة، وامسحها لإلغاء الحد.
tasks-no-limit = بلا حد
tasks-leave-empty-for-no = اتركه فارغًا لإلغاء الحد
tasks-most-actions = أقصى عدد من الإجراءات
tasks-most-minutes = أقصى عدد من الدقائق
tasks-agent-hand-over = الوكيل الذي يتسلّم
tasks-model-hand-over = النموذج الذي يتسلّم
tasks-reasoning-effort = جهد الاستدلال
tasks-model-default = افتراضي النموذج
tasks-why-hand-over = سبب التسليم
tasks-hand-over-phase-2 = تسليم المرحلة · { $role }
tasks-confirm-hand-over = تأكيد التسليم
tasks-pass-phase-another-agent = سلّم هذه المرحلة إلى وكيل آخر ليتابعها. يُسجَّل السبب وما سُلِّم في سجل المهمة؛ وتبقى المراجعة كما هي.
tasks-tracker-name = اسم المتتبع
tasks-task-number-or-link = رقم المهمة أو رابطها
tasks-or-paste-reference-json = أو الصق JSON المرجع
tasks-external-tracker-reference-2 = مرجع في متتبع خارجي
tasks-save-reference = حفظ المرجع
tasks-import-json = استيراد JSON
tasks-reference-kept-only-on = يُحفظ المرجع على هذا الحاسوب فقط ولا يُزامَن عبر الإنترنت. سجلات Coevon هي التي تقرر حكم المراجعة دائمًا.
tasks-task-record = سجل المهمة
tasks-copy = نسخ
tasks-copied-what-s-shown = نُسخ المعروض
tasks-reading = جارٍ القراءة…
tasks-text-19 = {" "}و{ $count ->
    [zero] لا مزيد
    [one] واحد آخر
    [two] اثنان آخران
    [few] { $count } أخرى
    [many] { $count } أخرى
   *[other] { $count } أخرى
}
tasks-default-effort = الجهد الافتراضي

## Kit
kit-working = جارٍ العمل
kit-by-hand = يدويًا
effort-minimal = أدنى
effort-low = منخفض
effort-medium = متوسط
effort-high = مرتفع
effort-xhigh = مرتفع جدًا
effort-max = أقصى
kit-you-implement = أنت تنفّذ
kit-implements = { $who } ينفّذ
kit-you-review = أنت تراجع
kit-reviews = { $who } يراجع
kit-job-reviews = { $job } ({ $checker }) يراجع
kit-duty-sep = ،{" "}
# Words a role's name holds, to pick its icon: the back end, design or the front end, the user.
role-word-backend = الخلفية
role-word-design = التصميم
role-word-user = المستخدم
# The built-in roles (assets/team.json), shown in the person's language; a project that renames one keeps its words.
team-role-backend = الواجهة الخلفية
team-role-design = التصميم العام، الواجهة الأمامية
team-duty-backend = الواجهة الخلفية والتنفيذ: كود العمل والاختبارات والبناء، ثم النشر وسجله بعد اجتياز المراجعة. لا يغيّر الواجهة الأمامية ولا يتخذ قرارات المنتج نيابةً عن المستخدم. الصرامة في الأدلة والإصلاحات والسجلات: المشكلة التي يجدها الفحص تُصلَح افتراضيًّا أو تُمرَّر مع علامة؛ ولا يُوقَف العمل إلا حيث لا يمكن استرجاع ما أُرسل، ولا تُضاف حواجز «احتياطًا». بعد التغيير يسجّله على الخريطة بالأمرين touched وrecord؛ وإذا لزم تقسيم الأقسام أو الخطوات أو الواجهات بشكل مختلف، يذكر ذلك في مذكرة التسليم، ويغيّر التصميم العام بنية الخريطة.
team-duty-design = البنية العامة وتقسيم الخطوات (خريطة البنية)، والواجهة الأمامية، ومستندات التسليم للواجهة الخلفية؛ يراجع كل تسليم من الواجهة الخلفية، ونتيجته واحدة من اثنتين فقط: «ناجح» أو «أُعيد مع طلب تغيير». لا يغيّر كود الواجهة الخلفية مباشرة: ما يجب أن تغيّره الواجهة الخلفية يُكتب لها طلب تغيير.

## Run overlay
run-workspace = مساحة العمل هذه
run-task = المهمة «{ $named }»
run-task-2 = مهمة
run-text = { $join }: { $text }
run-in-plan-changed = ضمن الخطة، تغيّرت
run-in-plan-not-changed = ضمن الخطة، لم تتغير
run-changed-outside-plan = تغيّرت خارج الخطة
run-workspace-2 = { $agent } · مساحة العمل هذه
run-task-3 = { $agent } · المهمة «{ $of }»
run-reading = جارٍ القراءة
run-waiting-for-review = بانتظار المراجعة
run-not-passed = لم ينجح
run-can-t-tell = يتعذّر الحكم
run-tests-pass = الاختبارات تنجح
run-tests-fail = الاختبارات تفشل
run-tests-expired = الاختبارات غير محدّثة
run-running = قيد التشغيل
run-waiting = بالانتظار
run-sent-back-redo = أُعيد للتعديل
run-passed-review = نجح في المراجعة
run-done = اكتمل
run-ran-end-no-verdict = عمل حتى النهاية دون حكم
run-stopped = متوقف
run-failed = فشل
run-merged = مدموج
run-running-2 = قيد التشغيل
run-done-2 = اكتمل
run-waiting-2 = بالانتظار
run-created = أُنشئ
run-inputs-outputs = المدخلات والمخرجات
run-what-takes-in-hands = ما يأخذه وما يسلّمه، والصيغ والحدود
run-invariants = الثوابت
run-conditions-must-hold-at = شروط يجب أن تتحقق دائمًا
run-performance-budget = ميزانية الأداء
run-limits-on-time-memory = حدود الوقت والذاكرة وعدد الاستدعاءات
run-things-must-never-do = أمور يجب ألا يفعلها أبدًا
run-approved-difference = فرق معتمد{" "}
run-general-delivery-standard = { $key } · معيار التسليم العام
run-new-step-stage = خطوة جديدة { $id } (القسم { $field }): { $field2 }
run-new-interface-module = وحدة واجهة جديدة { $id }: { $field }
run-retire-step-moved = إيقاف الخطوة { $id }، نُقلت إلى { $field }
run-stage-s-handoff-becomes = يصبح تسليم القسم { $field }: { $field2 }
run-text-2 = { $flag }{ $field } { $field2 } → { $field3 }
run-text-3 = : { $label }
run-kind = النوع { $kind }
run-group = المجموعة { $group }
run-code = الكود{" "}
run-modules = الوحدات{" "}
run-via = عبر{" "}
run-depends-on = يعتمد على{" "}
run-proposal-needs-at-least = يحتاج الاقتراح إلى فرق واحد على الأقل
run-difference-has-no-key = فرق بلا مفتاح
run-difference-key-has-spaces = مفتاح الفرق { $key } فيه مسافات في أوله أو آخره
run-difference-key-used-twice = مفتاح الفرق { $key } مستخدم مرتين
run-operation-in-change-isn = العملية «{ $op }» في التغيير { $key } غير معروفة
run-change-has-content-isn = في التغيير { $key } محتوى غير معروف: { $join }
run-difference-has-no-id = الفرق { $key } بلا id
run-difference-s-id-has = id الفرق { $key } فيه مسافات في أوله أو آخره
run-difference-in-use-or = الفرق { $key }: { $id } مستخدم أو موقوف
run-difference-isn-t-valid = الفرق { $key }: { $id } ليس id قسم أو خطوة صالحًا
run-difference-has-no-title = الفرق { $key } بلا عنوان (title)
run-difference-has-no-what = الفرق { $key } بلا وصف (what)
run-difference-new-step-needs = الفرق { $key }: الخطوة الجديدة تحتاج موضع كود
run-difference-isn-t-valid-2 = الفرق { $key }: { $id } ليس id وحدة صالحًا
run-difference-has-no-name = الفرق { $key } بلا اسم (name)
run-difference-code-location-can = الفرق { $key }: لا يمكن أن يكون موضع الكود فارغًا
run-difference-code-location-must = الفرق { $key }: يجب أن يكون موضع الكود داخل جذر المصدر ({ $reference })
run-difference-doesn-t-say = الفرق { $key } لا يذكر أي خطوة تُوقَف (id)
run-difference-step-can-t = الفرق { $key }: لا يمكن إيقاف الخطوة { $id }
run-difference-handoff-refers-stage = الفرق { $key }: التسليم يشير إلى قسم غير موجود
run-difference-has-no-handoff = الفرق { $key } بلا تسمية للتسليم
run-difference-needs-both-ends = الفرق { $key } يحتاج طرفي التدفق، from وto
run-difference-remove-must-be = الفرق { $key }: يجب أن يكون remove نعم أو لا
run-difference-unknown-kind-flow = الفرق { $key }: نوع تدفق غير معروف { $group }
run-difference-several-differences-change = الفرق { $key }: عدة فروق تغيّر التدفق نفسه
run-difference-depends-on-must = الفرق { $key }: يجب أن يكون depends_on قائمة نصوص غير فارغة
run-difference-refers-difference-doesn = الفرق { $key } يشير إلى فرق غير موجود
run-difference-retirement-destination-doesn = الفرق { $key }: وجهة الإيقاف غير موجودة أو موقوفة
run-difference-via-must-be = الفرق { $key }: يجب أن يكون via قائمة نصوص غير فارغة
run-difference-modules-must-be = الفرق { $key }: يجب أن يكون modules قائمة نصوص غير فارغة
run-difference-refers-interface-module = الفرق { $key } يشير إلى وحدة واجهة غير موجودة
run-difference-flow-refers-something = الفرق { $key }: التدفق يشير إلى شيء غير موجود أو موقوف
run-difference-flow-remove-doesn = الفرق { $key }: التدفق المراد إزالته غير موجود
run-remove = إزالة{" "}
run-add = إضافة{" "}
run-loop = حلقة
run-jump = قفزة

panels-step-by-step-review = المراجعة خطوة خطوة

## Run panels
panels-agent-says = { $agent } (بحسب الوكيل)
panels-asked = سأل { $who } · { $join }
panels-task = {" "}· المهمة «{ $of }»
panels-or-write-your-own = أو اكتب إجابتك الخاصة
panels-write-answer = اكتب إجابة
panels-answer-write-into-map = الإجابة وكتابتها في سجل الخريطة
panels-you-picked-option-also = اخترت خيارًا وكتبت إجابة أيضًا؛ تُستخدم إجابتك. امسح المربع لاستخدام الخيار.
panels-pick-option-first-or = اختر خيارًا أولًا، أو اكتب إجابتك الخاصة.
panels-open-map-first = افتح خريطة أولًا.
panels-writing-map-history = جارٍ الكتابة في سجل الخريطة…
panels-map-history = سجل الخريطة
panels-map-history-task = سجل خريطة المهمة «{ $of }»
panels-written-from-now-on =
    كُتب في { $where }: { $answer }
    من الآن يظهر هذا القرار عند البحث عن { $join } بـ where، وعند أي إعادة.
panels-not-written-map = لم يُكتب في الخريطة:{" "}
panels-edit-as-form = التحرير كنموذج
panels-edit-json = تحرير JSON
panels-difference-key-key = مفتاح الفرق (key)
panels-keys-differences-depends-on = مفاتيح الفروق التي يعتمد عليها (اختياري، مفتاح في كل سطر)
panels-stage-stage = القسم (stage)
panels-step-id-id = id الخطوة (id)
panels-title-title = العنوان (title)
panels-what-does-what = ما تفعله (what)
panels-code-locations-one-per = مواضع الكود (موضع في كل سطر)
panels-modules-involved-optional-one = الوحدات المعنية (اختياري، وحدة في كل سطر)
panels-module-id-id = id الوحدة (id)
panels-name-name = الاسم (name)
panels-kind-optional-kind = النوع (اختياري، kind)
panels-group-optional-group = المجموعة (اختياري، group)
panels-what-does-optional-what = ما تفعله (اختياري، what)
panels-code-locations-optional-one = مواضع الكود (اختياري، موضع في كل سطر)
panels-via-modules-optional-one = الوحدات الوسيطة (اختياري، وحدة في كل سطر)
panels-step-id-retire-id = id الخطوة المراد إيقافها (id)
panels-moved-destination = نُقلت إلى (destination)
panels-kind-flow-group = نوع التدفق (group)
panels-from-from = من (from)
panels-text = إلى (to)
panels-label-label = التسمية (label)
panels-remove-existing-flow-remove = إزالة التدفق الحالي (remove)
panels-entry-empty = هذا الإدخال فارغ
panels-entry-has-undefined-operation = في هذا الإدخال عملية غير معرّفة أو حقول خاصة؛ تابع تحريره كـ JSON.
panels-json-can-t-be = تعذّرت قراءة JSON؛ أصلحه قبل العودة إلى النموذج: { $message }
panels-use-entry = استخدام هذا الإدخال
panels-entry-can-t-be = تعذّرت قراءة هذا الإدخال، فلم يتغير شيء: { $message }
panels-map-difference-proposal = اقتراح فروق للخريطة { $name }
panels-version = {" "}· الإصدار { $version }
panels-submitted-on = أرسله { $who } · على { $join }
panels-approve = اعتماد
panels-reject = رفض
panels-restore-original-proposal = استعادة الاقتراح الأصلي
panels-reading-map-proposal-s = جارٍ قراءة خريطة مهمة الاقتراح…
panels-can-t-approve = لا يمكن الاعتماد:{" "}
panels-every-difference-has-been = حُذفت كل الفروق؛ اختر استعادة الاقتراح الأصلي أو رفض.
panels-text-2 = { $key }  { $describe }
panels-edit = تحرير
panels-delete = حذف
panels-edit-entry = تحرير هذا الإدخال
panels-take-entry-out-proposal = إخراج هذا الإدخال من الاقتراح
panels-entry-edited-dashed-lines = حُرّر الإدخال { $index } وحُدّثت الخطوط المتقطعة على الخريطة؛ ويعتمد الاعتماد المحتوى المحرَّر.
panels-entry = الإدخال { $index }: { $err }
panels-one-entry-taken-out = أُخرج إدخال واحد وحُدّثت الخطوط المتقطعة على الخريطة؛ ولا يشمله الاعتماد.
panels-approving = جارٍ الاعتماد…
panels-rejecting = جارٍ الرفض…
panels-sent-waiting-for-result = أُرسل؛ بانتظار النتيجة…
panels-not-sent-what-you = لم يُرسل؛ ما ملأته لا يزال هنا.
panels-approved-proposal-added-do = اعتُمد الاقتراح { $name } ({ $count ->
    [zero] { $count } إدخالات
    [one] إدخال واحد
    [two] إدخالان
    [few] { $count } إدخالات
    [many] { $count } إدخالًا
   *[other] { $count } إدخال
}) وأُضيف إلى قائمة الأعمال؛ وتتحقق المراجعة من تنفيذ كل إدخال.
panels-rejected-proposal-version-won = رُفض الاقتراح { $name }؛ لن يدخل هذا الإصدار قائمة الأعمال.
panels-not-approved = لم يُعتمد:{" "}
panels-not-rejected = لم يُرفض:{" "}
panels-can-t-read-map = تعذّرت قراءة خريطة مهمة الاقتراح:{" "}
panels-proposal-s-original-content = استُعيد المحتوى الأصلي للاقتراح، واستُعيدت معه الخطوط المتقطعة على الخريطة.
panels-log = سجل
panels-call-trace = تتبع الاستدعاءات
panels-serial = منفذ تسلسلي
panels-can-capture = التقاط CAN
panels-write-file-path-first = اكتب مسار الملف أولًا.
panels-file-must-be-in = يجب أن يكون الملف في مساحة العمل { $repo }.
panels-path-can-t-contain = لا يمكن أن يحتوي المسار على «..».
panels-no-evidence-attached-yet = لا أدلة مرفقة بعد.
panels-from = من { $who }
panels-not-known-which-commit = {" "}· لا يُعرف الإيداع الذي يتبعه
panels-attach-evidence-file = إرفاق ملف دليل
panels-file-in-workspace-such = ملف في مساحة العمل، مثل logs/run.log
panels-kind = النوع
panels-attach = إرفاق
panels-map-no-longer-has = لم تعد الوحدة { $module } في الخريطة.
panels-attaching = جارٍ الإرفاق…
panels-attached-refreshing-evidence-list = أُرفق بـ { $module }؛ جارٍ تحديث قائمة الأدلة.
panels-not-attached = لم يُرفق:{" "}
panels-text-3 = { $count ->
    [zero] لا بنود.
    [one] نجح بند واحد.
    [two] نجح البندان.
    [few] نجحت البنود الـ { $count } كلها.
    [many] نجحت البنود الـ { $count } كلها.
   *[other] نجحت البنود الـ { $count } كلها.
}
panels-items-didn-t-pass = { $failed } من { $count } بنود لم تنجح أو تعذّر الحكم عليها، لذا لم ينجح هذا التسليم بالكامل
panels-steps-didn-t-pass = ؛ والخطوات التي لم تنجح معلَّمة بالأحمر على الخريطة وفي التدفق.
panels-content-changed = تغيّر المحتوى
panels-moved = نُقل
panels-can-t-be-found = يتعذّر العثور عليه
panels-ambiguous-needs-confirming = ملتبس، يحتاج تأكيدًا
panels-needs-another-check = يحتاج تحققًا آخر
panels-out-scope = خارج النطاق
panels-map-changes = تغييرات الخريطة
panels-check-again = التحقق مرة أخرى
panels-work-out-again-from = إعادة الحساب من الكود الحالي لشجرة عمل المهمة
panels-task-s-map-compared = خريطة هذه المهمة مقارنةً بالإسناد
panels-code-locations-all-still = لا تزال كل مواضع الكود مطابقة.
panels-changed-code-locations = مواضع الكود المتغيرة ({ $count })
panels-implementation-changed = تغيّر التنفيذ
panels-signature-changed = تغيّر التوقيع
panels-calls-changed = تغيّرت الاستدعاءات
panels-moved-2 = نُقل
panels-text-4 = { $ownerId }{ $anchorId }  { $anchorStatus }
panels-steps-modules-changed = الخطوات والوحدات المتغيرة:{" "}
panels-out-scope-these-files = خارج النطاق: هذه الملفات خارج المجموعة المسموح بها — { $join }
panels-no-new-functions-off = لا دوال جديدة خارج الخريطة.
panels-new-functions-off-map = دوال جديدة خارج الخريطة ({ $count })
panels-into-step = إلى خطوة…
panels-write-function-into-chosen = كتابة هذه الدالة في مواضع كود الخطوة المختارة (في خريطة المهمة، وتُدمج مع التسليم)
panels-not-part-flow = ليست جزءًا من التدفق
panels-mark-as-not-part = التعليم كجزء خارج التدفق: لن تذكرها تغييرات الخريطة اللاحقة ولا touched بعد الآن
panels-marking-as-not-part = جارٍ تعليم { $code } كجزء خارج التدفق…
panels-adding = جارٍ إضافة { $code } إلى { $step }…
panels-marked-as-not-part = عُلِّم كجزء خارج التدفق: { $code }. لن تذكره تغييرات الخريطة اللاحقة ولا touched بعد الآن.
panels-added-s-in-task = أُضيف إلى { $step }: { $code }. هو في خريطة المهمة ويُدمج مع التسليم.
panels-not-written-task-s = لم يُكتب في خريطة المهمة:{" "}
panels-checking-task-worktree = جارٍ التحقق من شجرة عمل المهمة…
panels-couldn-t-read-map = تعذّرت قراءة تغييرات الخريطة:{" "}

## Chat
chat-ask = سؤال
chat-technical-plan = خطة تقنية
chat-requirement = متطلب
chat-show-every-conversation-in = إظهار كل محادثات هذا المشروع
chat-new-conversation = محادثة جديدة
chat-message-draft = مسودة الرسالة
chat-add-project-file-or = إضافة ملف من المشروع (أو اكتب ‎@المسار)
chat-open-commands-or-type = فتح الأوامر (أو اكتب / في مسودة فارغة)
chat-see-what-will-be = رؤية ما سيُرسل
chat-what-agent-gets-time = ما يتلقاه الوكيل هذه المرة
chat-send = إرسال
chat-send-read-only-ctrl = إرسال للقراءة فقط (Ctrl+Enter)
chat-stop = إيقاف
chat-conversation = المحادثة
chat-say-how-plan-should = قل كيف يجب أن تتغير الخطة
chat-ask-about-project-answers = اسأل عن هذا المشروع؛ الإجابات للقراءة فقط ولا تغيّر أي ملف
chat-say-how-you-d = قل كيف تريد تغييره، واحصل على خطة تقنية
chat-in-your-own-words = بكلماتك: من يحتاج إلى إنجاز ماذا
chat-text = { $providerName } · { $c } · { $effortName }
chat-choose-model = { $providerName } اختر نموذجًا · { $effortName }
chat-model-settings = إعدادات النموذج: { $full }
chat-choose-read-only-agent = اختيار وكيل القراءة فقط والنموذج وجهد الاستدلال
chat-neighbors = الجيران
chat-past-decisions = قرارات سابقة
chat-file = ملف
chat-other = أخرى
chat-what-agent-gets-time-2 = ما يتلقاه الوكيل هذه المرة: { $count ->
    [zero] { $count } عناصر
    [one] عنصر واحد
    [two] عنصران
    [few] { $count } عناصر
    [many] { $count } عنصرًا
   *[other] { $count } عنصر
}، { $size }
chat-gets-what-s-listed = يتلقى { $who } ما هو مذكور أدناه وهذه المحادثة. ويمكنه أيضًا قراءة ملفات هذا المستودع دون تغييرها.
chat-gets-only-what-s = يتلقى { $who } ما هو مذكور أدناه وهذه المحادثة فقط؛ ولا يمكنه قراءة الملفات ولا تشغيل الأوامر.
chat-once-you-pick-steps = بعد اختيار خطوات أو ملفات، يُذكر كل منها هنا مع حجمه.
chat-looks-like-secret = يبدو سرًّا
chat-no-steps-or-files = لم تُحدَّد خطوات أو ملفات.
chat-in-all-limit-over = { $size } إجمالًا، والحد { $size2 }. ما يتجاوز الحد لا يُقتطع منه شيء؛ بل لا يُرسل.
chat-message-body-draft-last = متن الرسالة هو المسودة وآخر أربع جولات من هذه المحادثة؛ وعند تعديل خطة تُضاف النسخة السابقة؛ ويُضاف إلى المتطلب الأدوار المتاحة ومعرّفات الخريطة وأسماؤها.
chat-attachment-looks-like-holds = يبدو أن مرفقًا يحوي سرًّا
chat-has-what-looks-like = في { $join } ما يشبه مفتاحًا أو كلمة مرور. بعد إرساله إلى وكيل لا يمكن استعادته. الإرسال على أي حال؟
chat-send-anyway = الإرسال على أي حال
chat-start-new-conversation = بدء محادثة جديدة؟
chat-reply-being-written-will = سيتوقف الرد الجاري كتابته. وتُحفظ المحادثة القديمة وأي مسودة لم تُرسل.
chat-stop-start = الإيقاف والبدء
chat-remove-from-context = إزالة { $step } من السياق
chat-remove-file = إزالة الملف { $file }
chat-add-selected-steps-context = إضافة الخطوات المحددة إلى السياق
chat-revising-current-plan-write = جارٍ تعديل الخطة الحالية؛ اكتب ملاحظاتك.
chat-cancel-feedback = إلغاء الملاحظات
chat-path-within-project = المسار داخل المشروع
chat-project-file = ملف المشروع
chat-pick-file-map-knows = اختر ملفًا تعرفه الخريطة، أو اكتب مسارًا آخر في المشروع.
chat-read-only-agent = وكيل للقراءة فقط
chat-model = النموذج
chat-refresh-models = تحديث النماذج
chat-waiting-for-reply = بانتظار رد
chat-ask-about-project = اسأل عن هذا المشروع
chat-answers-look-only-at = لا تعتمد الإجابات إلا على ما تقدّمه، ولا تغيّر أي ملف.
chat-see-plan-first-then = اطّلع على الخطة أولًا، ثم قرّر هل تغيّر
chat-pick-steps-add-them = اختر خطوات وأضفها إلى السياق؛ ويمكن أن تذهب الخطة مباشرة إلى قائمة الأعمال.
chat-start-from-business-goal = ابدأ من هدف العمل
chat-you-ll-see-goal = سترى أولًا الهدف والتدفق وشروط القبول. لا يُسند شيء قبل تأكيدك.
chat-earlier = الأقدم
chat-later = الأحدث
chat-asked-for = المطلوب { $requested }
chat-dispatched = أُسند
chat-text-2 = { $name } { $state }{ $task }
chat-model-service-says-round = تقول خدمة النموذج إن هذه الجولة استخدمت هذا النموذج
chat-chose = النموذج المختار: { $requested }
chat-model-service-didn-t = لم تذكر خدمة النموذج أي نموذج استخدمت؛ هذا هو الذي اخترته
chat-not-finished = لم يكتمل
chat-version = { $t } · الإصدار { $version }
chat-copy-original-text = نسخ النص الأصلي
chat-original-text-copied = نُسخ النص الأصلي
chat-business-goal = هدف العمل
chat-how-people-will-use = كيف سيستخدمه الناس
chat-what-counts-as-done = ما الذي يُعد منجزًا
chat-past-versions-are-for = الإصدارات السابقة للاطلاع فقط.
chat-round-s-usage = استهلاك هذه الجولة: { $line }
chat-give-feedback = إبداء ملاحظات
chat-move-do = نقل إلى قائمة الأعمال
chat-plan-has-no-work = لا عناصر عمل في هذه الخطة مسندة إلى أدوار، فلا شيء يُنقل إلى قائمة الأعمال.
chat-technical-breakdown = التفصيل التقني
chat-alternatives = البدائل
chat-differences-between-versions = الفروق بين الإصدارات
chat-what-was-sent = ما أُرسل
chat-requested-model = النموذج المطلوب { $requested } · { $t }
chat-selected-steps = الخطوات المختارة{"  "}
chat-attachments = المرفقات{"  "}
chat-run-evidence = أدلة التشغيل
chat-records-looked-at = سجل الاطلاع
chat-find-on-map = العثور على { $id } في الخريطة
chat-item-isn-t-tied = هذا العنصر غير مرتبط بأي خطوة في الخريطة بعد.
chat-after-adding-do-list = بعد إضافته إلى قائمة الأعمال، املأ الملفات التي يجوز له تغييرها.
chat-add-only-item-do = إضافة هذا العنصر وحده إلى قائمة الأعمال
chat-version-same = هذا الإصدار مطابق.
chat-choose-model-2 = اختر نموذجًا
chat-default-reasoning-effort = جهد الاستدلال الافتراضي
chat-current-plan = الخطة الحالية
chat-past-plan = خطة سابقة
chat-effort = الجهد { $name }

## Map layout
layout-main-path = المسار الرئيسي
layout-off-main-path = خارج المسار الرئيسي
layout-interface-modules = وحدات الواجهات
layout-used-by-no-step = لا تستخدمها أي خطوة

## Map
graph-exit = مخرج
graph-text = { $kind }: { $label }
graph-used-by = { $name } ({ $kind })
    {""}{ $what }
    تستخدمها { $count ->
    [zero] { $count } خطوات
    [one] خطوة واحدة
    [two] خطوتان
    [few] { $count } خطوات
    [many] { $count } خطوةً
   *[other] { $count } خطوة
}
graph-run-evidence-attached-see = 
    أُرفق { $evidenceCount ->
    [zero] { $evidenceCount } أدلة تشغيل
    [one] دليل تشغيل واحد
    [two] دليلا تشغيل
    [few] { $evidenceCount } أدلة تشغيل
    [many] { $evidenceCount } دليلًا للتشغيل
   *[other] { $evidenceCount } دليل تشغيل
}؛ اطّلع عليها في لوحة الخصائص أو صفحة الواجهات
graph-draft-worked-out-from =
    {""}
    مسودة: مستنتجة من الكود، لم تُراجَع بعد
graph-click-select-whole-stage =
    {""}
    انقر لتحديد القسم كله
graph-state = الحالة:{" "}
graph-review = المراجعة { $resultLabel }: { $checkLabel } · { $reason }
graph-not-passed-in-all = {" "}({ $failedCount } لم تنجح إجمالًا)
graph-code-changed-so-old = : تغيّر الكود، فلا تُحسب النتائج القديمة نجاحًا
graph-click-question-mark-answer = { $count ->
    [zero] { $count } أسئلة مفتوحة
    [one] سؤال مفتوح واحد
    [two] سؤالان مفتوحان
    [few] { $count } أسئلة مفتوحة
    [many] { $count } سؤالًا مفتوحًا
   *[other] { $count } سؤال مفتوح
}؛ انقر علامة الاستفهام للإجابة
graph-link = رابط
graph-text-2 = { $laneLabel } · { $count ->
    [zero] { $count } خطوات
    [one] خطوة واحدة
    [two] خطوتان
    [few] { $count } خطوات
    [many] { $count } خطوةً
   *[other] { $count } خطوة
}
graph-parallel = {" "}· متوازية
graph-draft-not-reviewed-yet = {" "}· مسودة، لم تُراجَع بعد
graph-progress = التقدّم:{" "}
graph-progress-agent-says = التقدّم (بحسب الوكيل):{" "}
graph-step-has-uncommitted-changes = في هذه الخطوة تغييرات غير مودَعة في مساحة العمل؛ انقر لرؤية الدوال التي تغيّرت
graph-changed = تغيّر
graph-click-answer = { $id } · { $count ->
    [zero] { $count } أسئلة مفتوحة
    [one] سؤال مفتوح واحد
    [two] سؤالان مفتوحان
    [few] { $count } أسئلة مفتوحة
    [many] { $count } سؤالًا مفتوحًا
   *[other] { $count } سؤال مفتوح
}؛ انقر للإجابة
graph-expired = غير محدّث
graph-open-questions = { $id } { $title } · أسئلة مفتوحة
graph-map-difference-proposal-waiting = اقتراح فروق للخريطة بانتظار الاعتماد { $name }
graph-version = {" "}· الإصدار { $ver }
graph-with-unapproved-edits = {" "}(مع تعديلات غير معتمدة)
graph-submitted-by = أرسله { $who }
graph-fix-before-can-be = { $issues ->
    [zero] لا مشكلات
    [one] مشكلة واحدة
    [two] مشكلتان
    [few] { $issues } مشكلات
    [many] { $issues } مشكلةً
   *[other] { $issues } مشكلة
} يجب إصلاحها قبل الاعتماد؛ انقر لمعرفة السبب
graph-click-edit-approve-or = انقر للتحرير أو الاعتماد أو الرفض
graph-new-step-invalid-stage = خطوة جديدة (قسم غير صالح)
graph-new-interface = واجهة جديدة { $id }
graph-retired-moved = موقوفة، نُقلت إلى { $field }
graph-handoff-becomes = يصبح التسليم: { $field }
graph-new-loop = حلقة جديدة
graph-new-jump = قفزة جديدة
graph-text-3 = :{" "}
graph-via = {" "}· عبر { $short }
graph-shared = {" "}· مشتركة، { $used ->
    [zero] { $used } خطوات
    [one] خطوة واحدة
    [two] خطوتان
    [few] { $used } خطوات
    [many] { $used } خطوةً
   *[other] { $used } خطوة
}
graph-text-4 = {" "}· { $used ->
    [zero] { $used } خطوات
    [one] خطوة واحدة
    [two] خطوتان
    [few] { $used } خطوات
    [many] { $used } خطوةً
   *[other] { $used } خطوة
}
graph-receive-read = تستقبل / تقرأ
graph-write = تكتب
graph-call = تستدعي
graph-configure = تهيّئ
graph-changed-2 = تغيّر
graph-not-passed = لم ينجح
graph-waiting-for-you = بانتظارك
graph-not-dispatched-yet = لم يُسند بعد
graph-not-finished = لم يكتمل
graph-reverted = تم التراجع
graph-state-unknown = الحالة غير معروفة
graph-requirement = المتطلب: { $goal }
graph-version-2 = الإصدار { $version }
graph-step-also-part = هذه الخطوة جزء أيضًا من { $more ->
    [zero] لا متطلبات أخرى
    [one] متطلب آخر
    [two] متطلبين آخرين
    [few] { $more } متطلبات أخرى
    [many] { $more } متطلبًا آخر
   *[other] { $more } متطلب آخر
}
graph-click-see-step-s =
    {""}
    انقر لرؤية سجل هذه الخطوة
graph-open-questions-2 = أسئلة مفتوحة
graph-claimed-agent-says = تولّاه (بحسب الوكيل)
graph-proposals-waiting-for-approval = اقتراحات بانتظار الاعتماد
graph-preview-reach = معاينة النطاق المتأثر
graph-only-outside-agents-in = الوكلاء الخارجيون في مساحة العمل هذه فقط
graph-only-task = المهمة «{ $named }» فقط
graph-only-one-task = مهمة واحدة فقط
graph-requirement-2 = المتطلب:{" "}

## Main window
main-search = بحث
main-clear-search-trace-selection = مسح البحث والتتبع والتحديد
main-map-flow-interfaces-do = الخريطة والتدفق والواجهات وقائمة الأعمال والتغييرات؛ ومع سير العمل الصارم المهام أيضًا
main-repo-group-s-repositories = مستودعات المجموعة حسب الرقم
main-find-in-repo-group = البحث في مجموعة المستودعات: أقسام كل المستودعات وخطواتها وواجهاتها
main-back-previous-or-next = العودة إلى الخريطة المفتوحة السابقة أو التالية، حتى بين المستودعات؛ وعند الدخول إلى العمق، الصعود مستوى واحدًا
main-move-between-steps = التنقل بين الخطوات
main-open-or-close-current = فتح علامات تبويب الصفحة الحالية أو إغلاقها
main-shift-arrow-keys-shift = Shift+الأسهم / Shift+النقر
main-select-run-flow = تحديد سلسلة من التدفق
main-ctrl-click-ctrl-space = Ctrl+النقر / Ctrl+المسافة
main-add-selection-one-at = الإضافة إلى التحديد واحدًا تلو الآخر
main-select-whole-stage = تحديد القسم كله
main-trace-downstream-upstream = التتبع باتجاه المصب / المنبع
main-add-do-list-in = الإضافة إلى قائمة الأعمال؛ وفي المحادثة: الإرسال
main-copy-ticked-do-items = نسخ عناصر قائمة الأعمال المؤشَّر عليها
main-show-or-hide-right = إظهار اللوحة الجانبية أو إخفاؤها
main-open-another-map = فتح خريطة أخرى
main-read-map-again = إعادة قراءة الخريطة
main-move-between-search-content = التنقل بين البحث والمحتوى واللوحة الجانبية
main-shift-f10-menu-key = Shift+F10 / مفتاح القائمة
main-context-menu = القائمة المختصرة
main-map-drag-wheel = الخريطة: سحب / عجلة
main-pan-shift-wheel-sideways = التحريك (Shift+العجلة أفقيًا)
main-map-ctrl-wheel-0 = الخريطة: Ctrl+العجلة، + / -، 0
main-zoom-fit-window = التكبير، الملاءمة للنافذة
main-map-double-click-empty = الخريطة: نقر مزدوج على مساحة فارغة
main-fit-window = الملاءمة للنافذة
main-zoom-fit-window-2 = التكبير { $text }، الملاءمة للنافذة
main-reading-again-failed-so = فشلت إعادة القراءة، فما يظهر هو المعروض سابقًا: { $message }
main-map-updated = حُدّثت الخريطة في { $version }
main-map-version = إصدار الخريطة { $version }
main-match-code = ⚠ { $count ->
    [zero] { $count } مواضع لا تطابق
    [one] موضع واحد لا يطابق
    [two] موضعان لا يطابقان
    [few] { $count } مواضع لا تطابق
    [many] { $count } موضعًا لا يطابق
   *[other] { $count } موضع لا يطابق
} الكود
main-map-file-changed-was = تغيّر ملف الخريطة وأُعيدت قراءته.
main-pick-folder-with-code = اختر مجلد الكود
main-see-sample-project = عرض المشروع النموذجي
main-open-map-file-kept = فتح ملف خريطة محفوظ في مكان آخر…
main-start-from-project = ابدأ بمشروع
main-pick-folder-with-code-2 = اختر مجلد الكود: تُفتح خريطته إن كانت له؛ وإلا تُرسم مسودة خريطة من الكود دون نموذج، لتراجعها أنت.
main-map-can-t-be = لا يمكن فتح هذه الخريطة
main-file-wasn-t-changed = لم يُغيَّر الملف. أصلحه واختر إعادة القراءة، أو افتح مشروعًا آخر.
main-open-another-project = فتح مشروع آخر…
main-project = المشروع: { $folderName }
main-copy-map-file-s = نسخ موقع ملف الخريطة
main-map-file-location-copied = نُسخ موقع ملف الخريطة
main-reason = السبب: { $problem }
main-text = { $traceName } { $count }
main-no = لا { $traceName }
main-text-2 = { $count ->
    [zero] لا نتائج
    [one] نتيجة واحدة
    [two] نتيجتان
    [few] { $count } نتائج
    [many] { $count } نتيجةً
   *[other] { $count } نتيجة
}
main-no-2 = { $join }{ $sel }: لا { $traceName }.
main-copied-change-order-for = نُسخ طلب التغيير لـ { $label }؛ الصقه لوكيلك.
main-file-not-found = الملف غير موجود: { $path }
main-can-t-open = تعذّر الفتح: { $message }
main-trace-downstream = التتبع باتجاه المصب
main-trace-upstream = التتبع باتجاه المنبع
main-add-do-list = إضافة إلى قائمة الأعمال
main-copy-ids = نسخ المعرّفات
main-copied = نُسخ: { $label }
main-how-use = طريقة الاستخدام…
main-add-new-project = إضافة إلى مشروع جديد…
main-open-code = فتح الكود
main-show-in-flow = إظهار في التدفق
main-show-on-map = إظهار على الخريطة
main-show-in-interfaces = إظهار في الواجهات
main-select-use = تحديد { $count ->
    [zero] الخطوات التي تستخدمها
    [one] الخطوة التي تستخدمها
    [two] الخطوتين اللتين تستخدمانها
    [few] الخطوات الـ { $count } التي تستخدمها
    [many] الخطوات الـ { $count } التي تستخدمها
   *[other] الخطوات الـ { $count } التي تستخدمها
}
main-code-repository =
    { $label }
    مستودع الكود { $repo }
main-others = {" "}وغيرها

## Interfaces
modules-text = { $name }، { $kind }
modules-run-evidence-latest = أدلة التشغيل: { $count } · الأحدث { $formatLabel } { $time }
modules-run-evidence = { $title } ({ $id }) · أدلة التشغيل ({ $count })
modules-pick-module-in-list = اختر وحدة من القائمة أولًا، ثم اطّلع على الأدلة أو أرفقها.
modules-run-evidence-kept-by = أدلة تشغيل { $title } ({ $id }): محفوظة حسب الوقت والإيداع الذي تتبعه؛ افتح أحدها لترى نصه.
modules-module-run-evidence = أدلة تشغيل الوحدة
modules-text-2 = { $count ->
    [zero] { $count } أطراف
    [one] طرف واحد
    [two] طرفان
    [few] { $count } أطراف
    [many] { $count } طرفًا
   *[other] { $count } طرف
}
modules-interrupts = المقاطعات { $join }
modules-dma = DMA { $join }
modules-via = عبر { $join }
modules-text-3 = { $count ->
    [zero] { $count } خطوات
    [one] خطوة واحدة
    [two] خطوتان
    [few] { $count } خطوات
    [many] { $count } خطوةً
   *[other] { $count } خطوة
}: { $join }{ $users }
modules-id-required = المعرّف (مطلوب)
modules-for-example-uart-debug = مثلًا: uart-debug، payment-api
modules-module-id-required = معرّف الوحدة، مطلوب
modules-name-required = الاسم (مطلوب)
modules-for-example-debug-serial = مثلًا: منفذ التصحيح التسلسلي، واجهة الدفع
modules-module-name-required = اسم الوحدة، مطلوب
modules-kind-optional = النوع (اختياري)
modules-for-example-serial-port = مثلًا: منفذ تسلسلي، خدمة API، قاعدة بيانات
modules-module-kind-optional = نوع الوحدة، اختياري
modules-group-optional = المجموعة (اختياري)
modules-for-example-leave-empty = مثلًا: { $join }؛ اتركه فارغًا لـ«أخرى»
modules-leave-empty-for-other = اتركه فارغًا لـ«أخرى»
modules-module-group-optional = مجموعة الوحدة، اختياري
modules-what-does-optional = ما تفعله (اختياري)
modules-what-module-offers-who = ما تقدّمه هذه الوحدة ومن يستخدمها
modules-module-description-optional = وصف الوحدة، اختياري
modules-code-locations-optional-one = مواضع الكود، اختياري: مسار في كل سطر، نسبةً إلى جذر مصدر الخريطة، أو ملف:رمز
modules-paths-relative-map-s = مسارات نسبةً إلى جذر مصدر الخريطة (لهذه الخريطة: جذر المستودع)، تُكتب ملف أو ملف:رمز.
modules-paths-relative-map-s-2 = مسارات نسبةً إلى جذر مصدر الخريطة { $root }/، تُكتب ملف أو ملف:رمز؛ ويعني drivers/uart.c المسار { $root }/drivers/uart.c.
modules-related-steps-optional = خطوات مرتبطة (اختياري)
modules-related-steps-pick-any = خطوات مرتبطة؛ اختر ما تشاء
modules-related-steps-optional-picked = خطوات مرتبطة (اختياري، اختير { $count })
modules-map-has-no-steps = لا خطوات في الخريطة بعد.
modules-add-module = إضافة وحدة
modules-add = إضافة
modules-adding = جارٍ الإضافة…
modules-map-s-open-has = تغيّرت الخريطة المفتوحة، فلن يكتب هذا النموذج شيئًا بعد الآن. أغلقه وأضف من جديد في الخريطة الجديدة.
modules-enter-module-id = أدخل معرّف الوحدة.
modules-module-id-can-t = لا يمكن أن يحتوي معرّف الوحدة على مسافات.
modules-map-already-has-module = في الخريطة وحدة أو خطوة بالمعرّف { $id } بالفعل؛ اختر غيره.
modules-enter-module-name = أدخل اسم الوحدة.
modules-code-locations-must-be = يجب أن تكون مواضع الكود مسارات نسبةً إلى جذر مصدر الخريطة، لا مطلقة ولا تحوي ..: { $trim }
modules-not-added = لم تُضف: { $message }

## Drill
drill-lines-are-calls-worked = الخطوط استدعاءات مستنتجة من الكود؛ لم يراجعها أحد.
drill-where-you-are = أين أنت
drill-reading-code-again = {" "}· جارٍ إعادة قراءة الكود
drill-couldn-t-read-level = تعذّرت قراءة هذا المستوى
drill-try-again = المحاولة مرة أخرى
drill-reading-code = جارٍ قراءة الكود…
drill-first-time-takes-few = تستغرق المرة الأولى بضع ثوانٍ؛ وبعدها يكون التنقل بين المستويات فوريًا.
drill-text = { $join } · { $at }
drill-agent-changing = وكيل يغيّرها
drill-function = الدالة { $shortName }، { $where }
drill-text-2 = ، { $changed }
drill-enter-see-what-calls = . ادخل لترى ما تستدعيه
drill-lines =
    { $str }
    { $str2 } الأسطر { $int }–{ $int2 }
drill-uses-interfaces =
    {""}
    تستخدم الواجهات: { $modules }
drill-text-3 = { $str }  { $where }
drill-enter = الدخول إلى { $str }
drill-lines-are-calls-worked-2 = الخطوط استدعاءات مستنتجة من الكود؛ لم يراجعها أحد
drill-glow-agent-changing = الهالة: وكيل يغيّرها
drill-green-frame-uncommitted-changes = الإطار الأخضر: تغييرات غير مودَعة
drill-no-functions-found = لم يُعثر على دوال
drill-worked-out-from-code = { $n ->
    [zero] { $n } دوال
    [one] دالة واحدة
    [two] دالتان
    [few] { $n } دوال
    [many] { $n } دالةً
   *[other] { $n } دالة
} · مستنتج من الكود
drill-from = من { $id }
drill-previous-step-enter = الخطوة السابقة { $id } { $title }؛ ادخلها
drill-text-4 = إلى { $id }
drill-next-step-enter = الخطوة التالية { $id } { $title }؛ ادخلها
drill-whole-file = الملف كاملًا · { $int ->
    [zero] { $int } دوال
    [one] دالة واحدة
    [two] دالتان
    [few] { $int } دوال
    [many] { $int } دالةً
   *[other] { $int } دالة
}
drill-file-enter = الملف { $fileName }، { $int ->
    [zero] { $int } دوال
    [one] دالة واحدة
    [two] دالتان
    [few] { $int } دوال
    [many] { $int } دالةً
   *[other] { $int } دالة
}؛ ادخله
drill-function-can-t-be = تعذّر العثور على هذه الدالة في الكود
drill-function-can-t-be-2 = { $title }: تعذّر العثور على هذه الدالة في الكود؛ يجب تحديث هذا الموضع على الخريطة
drill-with-name = { $title }: { $count } بهذا الاسم
drill-functions-are-named-pick = { $count } دوال باسم { $title }؛ اختر واحدة للدخول
drill-text-5 = { $count ->
    [zero] { $count } دوال
    [one] دالة واحدة
    [two] دالتان
    [few] { $count } دوال
    [many] { $count } دالةً
   *[other] { $count } دالة
}
drill-text-6 = { $files ->
    [zero] { $files } ملفات
    [one] ملف واحد
    [two] ملفان
    [few] { $files } ملفات
    [many] { $files } ملفًا
   *[other] { $files } ملف
}
drill-step-has-no-code = لا موضع كود لهذه الخطوة
drill-worked-out-from-code-2 = {" "}· مستنتج من الكود
drill-more-not-drawn = ؛ { $more } أخرى لم تُرسم
drill-stage-has-not-drawn = في هذا القسم { $more ->
    [zero] لا دوال أخرى
    [one] دالة أخرى لم تُرسم
    [two] دالتان أخريان لم تُرسما
    [few] { $more } دوال أخرى لم تُرسم
    [many] { $more } دالةً أخرى لم تُرسم
   *[other] { $more } دالة أخرى لم تُرسم
}؛ ادخل إحدى خطواته لترى كل دوالها.
drill-file-has-not-drawn = في هذا الملف { $more ->
    [zero] لا دوال أخرى
    [one] دالة أخرى لم تُرسم
    [two] دالتان أخريان لم تُرسما
    [few] { $more } دوال أخرى لم تُرسم
    [many] { $more } دالةً أخرى لم تُرسم
   *[other] { $more } دالة أخرى لم تُرسم
}؛ يمكنك الوصول إليها من الدوال التي تستدعيها.
drill-step-has-no-code-2 = لا موضع كود لهذه الخطوة على مستوى الدالة.
drill-no-step-uses-yet = لا تستخدمها أي خطوة بعد
drill-used-by-worked-out = تستخدمها { $list ->
    [zero] { $list } خطوات
    [one] خطوة واحدة
    [two] خطوتان
    [few] { $list } خطوات
    [many] { $list } خطوةً
   *[other] { $list } خطوة
} · { $total ->
    [zero] { $total } دوال
    [one] دالة واحدة
    [two] دالتان
    [few] { $total } دوال
    [many] { $total } دالةً
   *[other] { $total } دالة
} · مستنتج من الكود
drill-calls = تستدعيها
drill-common = الشائعة: { $names }{ $common }
drill-called-from-many-places = { $count ->
    [zero] لا دوال شائعة تستدعيها
    [one] دالة شائعة واحدة تستدعيها
    [two] دالتان شائعتان تستدعيهما
    [few] { $count } دوال شائعة تستدعيها
    [many] { $count } دالةً شائعة تستدعيها
   *[other] { $count } دالة شائعة تستدعيها
}: تُستدعى من مواضع كثيرة فطُويت. افتحها لتختار واحدة وتدخلها
drill-calls-2 = تستدعي
drill-library-functions-or-code = { $outside ->
    [zero] لا استدعاءات أخرى
    [one] استدعاء آخر يذهب
    [two] استدعاءان آخران يذهبان
    [few] { $outside } استدعاءات أخرى تذهب
    [many] { $outside } استدعاءً آخر يذهب
   *[other] { $outside } استدعاء آخر يذهب
} إلى دوال مكتبات أو كود خارج هذا المشروع، ولم تُرسم.
drill-who-calls = من يستدعيها
drill-nobody-found-calling = لم يُعثر على من يستدعيها
drill-what-calls = ما تستدعيه
drill-calls-no-function-in = لا تستدعي أي دالة في هذا المشروع
drill-uses = تستخدم { $name }
drill-enter-interface-see-functions = الدخول إلى الواجهة { $name } لرؤية الدوال التي تستخدمها
drill-function-has-no-recorded = لا استدعاءات مسجلة لهذه الدالة؛ لا يُرى إلا كودها.
drill-code-only-no-calls = كود فقط، بلا استدعاءات
drill-called-from-calls-worked = تُستدعى من { $callerCount ->
    [zero] { $callerCount } مواضع
    [one] موضع واحد
    [two] موضعين
    [few] { $callerCount } مواضع
    [many] { $callerCount } موضعًا
   *[other] { $callerCount } موضع
} · تستدعي { $calleeCount } · مستنتج من الكود
drill-tests = الاختبارات · { $count }
drill-folded-open-pick-one = { $count ->
    [zero] { $count } اختبارات
    [one] اختبار واحد
    [two] اختباران
    [few] { $count } اختبارات
    [many] { $count } اختبارًا
   *[other] { $count } اختبار
} ({ $verb })، مطوية. افتحها لتختار واحدًا وتدخله
drill-or = {" "}أو{" "}
drill-maybe = ربما { $names }
drill-function-may-be-code = قد تكون الدالة ({ $verb }) هي { $names }؛ في الكود عدة دوال بهذا الاسم، اختر واحدة للدخول
drill-more-not-drawn-2 = { $more } أخرى لم تُرسم.
drill-brief-more = { $more ->
    [one] دالة أخرى
    [two] دالتان أخريان
    [few] { $more } دوال أخرى
    [many] { $more } دالة أخرى
   *[other] { $more } دالة أخرى
    }
drill-evidence = أدلة الاستدعاء · { $count }
drill-unverified = استُبعدت تطابقات غير مؤكدة عددها { $count }
drill-rust-module = يشير مسار الوحدة إلى هذا التعريف. أُضيف الاستدعاء.
drill-rust-macro = يُستخدم الاسم هنا لماكرو. تعذّر تأكيد استدعاء الدالة.
drill-rust-method = هذا استدعاء لطريقة كائن. قد لا تكون الدالة المستقلة بالاسم نفسه ذات صلة.
drill-cross-language = اللغتان مختلفتان. لم يتأكد وجود رابط بينهما.
drill-call-site = عرض موضع الاستدعاء
drill-definition = عرض التعريف
drill-brief-outside-calls = { $outside ->
    [one] استدعاء واحد
    [two] استدعاءان
    [few] { $outside } استدعاءات
    [many] { $outside } استدعاءً
   *[other] { $outside } استدعاء
    } لدوال مكتبة أو شيفرة خارجية
drill-more = {" "}و{ $count } أخرى

## Dispatch review
review-back-do = العودة إلى قائمة الأعمال
review-dispatch-review-sheet = ورقة مراجعة الإسناد
review-branch = { $count ->
    [zero] { $count } عناصر
    [one] عنصر واحد
    [two] عنصران
    [few] { $count } عناصر
    [many] { $count } عنصرًا
   *[other] { $count } عنصر
} · { $count2 ->
    [zero] { $count2 } أدوار
    [one] دور واحد
    [two] دوران
    [few] { $count2 } أدوار
    [many] { $count2 } دورًا
   *[other] { $count2 } دور
} · الفرع { $branch }
review-checking-permissions-on-computer = جارٍ التحقق من الأذونات على هذا الحاسوب…
review-check-again = التحقق مرة أخرى
review-confirm-create-tasks = التأكيد وإنشاء المهام
review-limits-for-each-round = حدود كل جولة
review-what-happens-at-limit = ماذا يحدث عند بلوغ حد؟
review-when-one-reached-round = عند بلوغ أحدها تتوقف الجولة وتعود إليك: امنح جولة أخرى، أو راجعها كما هي، أو أوقفها. اتركه فارغًا لإلغاء الحد. كل وكيل يحسب الإجراءات والدقائق.
review-deal-with-first = { $count ->
    [zero] لا مشكلات
    [one] مشكلة واحدة
    [two] مشكلتان
    [few] { $count } مشكلات
    [many] { $count } مشكلةً
   *[other] { $count } مشكلة
} يجب معالجتها أولًا
review-checking-permissions-on-computer-2 = جارٍ التحقق من الأذونات على هذا الحاسوب
review-step-sends-no-model = لا ترسل هذه الخطوة أي طلب إلى نموذج.
review-permission-check-passed-on = نجح التحقق من الأذونات على هذا الحاسوب
review-freezing-only-creates-separate = التجميد ينشئ أشجار عمل منفصلة فقط ولا يشغّل أي نموذج. أنت من يبدأ التنفيذ والمراجعة من المهام.
review-scope-complete = النطاق مكتمل
review-checking-permissions-on-computer-3 = سيُتحقق بعد ذلك من الأذونات على هذا الحاسوب؛ لا ترسل هذه الخطوة أي طلب إلى نموذج.
review-items-picked = العناصر المختارة
review-agent-can-t-implement = لا يمكن لهذا الوكيل التنفيذ
review-how-review-works = كيف تعمل المراجعة
review-implementing-agent = وكيل التنفيذ
review-how-s-reviewed = طريقة المراجعة
review-review-model = نموذج المراجعة
review-review-effort = جهد المراجعة
review-who-reviews = من يراجع
review-you = أنت
review-reviewing-role = { $name }: الدور المراجِع
review-choose-or-type-model = اختر نموذجًا أو اكتبه
review-order = الترتيب
review-what-s-sent = ما يُرسل
review-role-may-change-only = لا يجوز لهذا الدور تغيير غير الملفات المؤشَّر عليها؛ والخروج عنها توقفه الخطوط الحمراء.
review-no-files-pick-go = لا ملفات للاختيار. عُد إلى قائمة الأعمال وأضف الملفات التي يجوز لهذا العنصر تغييرها.
review-no-required-tests-add = لا اختبارات مطلوبة. أضفها هنا عند الحاجة؛ وتُضبط الأوامر في المهام.
review-test-name-for-example = اسم الاختبار، مثلًا billing-check
review-add-required-test = { $name }: إضافة اختبار مطلوب
review-only-one-role-so = دور واحد فقط، فلا ترتيب يُضبط.
review-once-ticked-role-starts = بعد التأشير، لا يبدأ هذا الدور إلا بعد أن يسلّم ذلك الدور.
review-implementation = التنفيذ · { $provider } · { $model }
review-at-start-gets-work = يتلقى عند البدء: العمل المطلوب، والملفات التي يجوز تغييرها، ودوره، والخطوات، ومذكرة تسليم المرحلة السابقة. ولا يغيّر شيئًا إلا داخل شجرة العمل الخاصة بهذه المهمة.
review-see-implementation-prompt-will = عرض موجّه التنفيذ الذي سيُجمَّد
review-copy-prompt = نسخ الموجّه
review-prompt-copied = نُسخ الموجّه
review-review-by-hand = المراجعة · يدويًا
review-you-look-at-delivery = أنت تطّلع على مذكرة التسليم والتغييرات ونتائج الاختبارات المطلوبة على هذا الحاسوب. لا يُرسل شيء إلى نموذج.
review-review = المراجعة · { $provider } · { $reviewModel }
review-at-review-gets-phase = يتلقى عند المراجعة: هدف المرحلة، والخطوات، والكود، ومذكرة التسليم، ونتائج الاختبارات المطلوبة.
review-looks-at-code-directly = ينظر في الكود مباشرة: يقرأ Codex الكود الحالي؛ وقبل بدئه تأكدت الخدمة الخلفية من أنه لا يستطيع تغيير شيء.
review-sees-only-what-s = لا يرى إلا ما يُرسل: إضافةً إلى هدف العمل والملفات التي يجوز تغييرها والتغييرات الفعلية (بما فيها تغييرات الخريطة المختارة)؛ ولا يستطيع فتح مجلد الكود.

## Map entry
entry-repository-already-has-map = لهذا المستودع خريطة بالفعل؛ وهي مفتوحة.
entry-read-code-draft-map = قراءة الكود ورسم مسودة خريطة
entry-open-map = فتح الخريطة
entry-make-map-for-repository = إنشاء خريطة للمستودع
entry-repository-reads-code-only = المستودع: { $repo }. يقرأ الكود فقط ولا يستدعي أي نموذج؛ وتُحفظ الخريطة في مجلد بيانات Coevon ولا يُكتب شيء في المستودع.
entry-another-dialog-still-open = لا يزال مربع حوار آخر مفتوحًا؛ أغلقه ثم أنشئ الخريطة.
entry-text = { $names }…
entry-something-unexpected-happened-didn = حدث أمر غير متوقع ولم يكتمل. السبب مسجل في السجل.
entry-background-service-isn-t = الخدمة الخلفية غير متصلة، فلا يمكن إنشاء خريطة الآن. حاول مرة أخرى بعد إعادة الاتصال.
entry-stopped-no-map-was = توقف؛ لم تُنشأ خريطة.
entry-stopping = جارٍ الإيقاف…
entry-stopped-word = توقف
entry-read-again = القراءة مجددًا
entry-stage-now = { $stage } · { $time }
entry-stage-listing = جرد الملفات
entry-stage-reading = قراءة الكود
entry-stage-unreadable = البحث عن الملف الذي تتعذر قراءته
entry-stage-relating = جمع الدوال والاستدعاءات
entry-stage-drafting = رسم مسودة الخريطة
entry-stage-checking = التحقق من الخريطة
entry-stage-unreadable-why = تعطّل قارئ الكود عند ملف واحد؛ جارٍ البحث عنه. بعدها يُستبعد، وفي المرة القادمة مباشرة.
entry-background-service-disconnected-map = انقطع اتصال الخدمة الخلفية ولم تُنشأ الخريطة. حاول مرة أخرى بعد إعادة الاتصال.
entry-map-wasn-t-made = لم تُنشأ الخريطة.
entry-map-wasn-t-made-2 = لم تُنشأ الخريطة؛ السبب في الرسائل.
entry-map-was-made-but = أُنشئت الخريطة لكن تعذّر فتحها. يمكنك فتحها من فتح الخريطة.
entry-keep-in-background = المتابعة في الخلفية
entry-can-keep-working = يمكنك طيّ هذا الحوار ومتابعة العمل. عندما تجهز الخريطة سيظهر تنبيه أعلى النافذة يتيح فتحها، وسيبقى المشروع الحالي معروضًا.
entry-drafting-pill = جارٍ إعداد مسودة الخريطة
entry-show-progress = عرض التقدم
entry-draft-ready-pill = الخريطة جاهزة
entry-draft-empty-what = { $name } · لم يُعثر على دوال يمكن رسمها. لا تحتوي الخريطة على خطوات بعد.
entry-draft-failed-pill = تعذّر إنشاء الخريطة
entry-draft-ready-announce = خريطة { $name } جاهزة. يمكنك فتحها من أعلى النافذة.
entry-drafting-what = { $name } · { $stage }
entry-draft-ready-what = { $name } · { $stages ->
    [zero] { $stages } أقسام
    [one] قسم واحد
    [two] قسمان
    [few] { $stages } أقسام
    [many] { $stages } قسمًا
   *[other] { $stages } قسم
}، { $steps ->
    [zero] { $steps } خطوات
    [one] خطوة واحدة
    [two] خطوتان
    [few] { $steps } خطوات
    [many] { $steps } خطوةً
   *[other] { $steps } خطوة
}
entry-from-map-you-can = ، وتصل الخريطة إلى { $covered } من أصل { $files } من ملفات المصدر الخاصة بالمشروع
entry-draft-made-was-worked = أُنشئت مسودة: { $stages ->
    [zero] { $stages } أقسام
    [one] قسم واحد
    [two] قسمان
    [few] { $stages } أقسام
    [many] { $stages } قسمًا
   *[other] { $stages } قسم
}، { $steps ->
    [zero] { $steps } خطوات
    [one] خطوة واحدة
    [two] خطوتان
    [few] { $steps } خطوات
    [many] { $steps } خطوةً
   *[other] { $steps } خطوة
}{ $share }. استُنتجت من الكود ولم يراجعها أحد بعد.
entry-no-function-in-code = تعذّر رسم أي دالة من الكود في الخريطة.
entry-map-with-no-steps = { $why } أُنشئت خريطة بلا خطوات بعد؛ ويمكن لوكيل رسمها.
entry-not-made-reason-in = لم تُنشأ. السبب في الرسائل أسفل النافذة.
entry-didn-t-succeed = لم ينجح
entry-text-2 = { $name }  { $word }
entry-draw-architecture-map-was = أُضيف العنصر «ارسم خريطة البنية» إلى قائمة الأعمال.
entry-have-agent-draw-map = طلب رسم الخريطة من وكيل
entry-map-has-no-steps = لا خطوات في هذه الخريطة بعد
entry-draft-from-code-or-agent = يمكن إعداد مسودة من الكود دون نموذج، عادةً في أقل من دقيقة (بضع دقائق للمشروع الكبير)، أو طلب رسمها من وكيل.
entry-draft-from-code = إعداد مسودة من الكود
entry-agent-reads-code-architecture = يقرأ وكيل الكود بطريقة خريطة البنية ويرسم الأقسام والخطوات والواجهات. عند الانتهاء يعود تحديثًا للخريطة لتراجعه، ويسري بعد مراجعتك.
entry-map-drawing-work-in = عمل رسم الخريطة في قائمة الأعمال
entry-once-you-review-dispatch = بعد أن تراجعه وتسنده يبدأ وكيل الرسم. عند الانتهاء يعود تحديثًا للخريطة لتراجعه، وتظهر الأقسام والخطوات هنا.
entry-map-being-drawn = الخريطة قيد الرسم
entry-once-agent-finishes-you = بعد أن ينتهي الوكيل وتراجع أنت، تظهر الأقسام والخطوات هنا.
entry-see-progress = عرض التقدّم
entry-background-service-isn-t-2 = الخدمة الخلفية غير متصلة، فلا يمكن إسناد شيء الآن. حاول مرة أخرى بعد إعادة الاتصال.
entry-nothing-fix-yet-have = لا شيء يُصلح بعد. اجعل وكيلًا يرسم الخريطة أولًا.
entry-map-drawing-work-already = عمل رسم الخريطة جارٍ بالفعل؛ عرض التقدّم
entry-map-fixing-work-already = عمل إصلاح الخريطة جارٍ بالفعل؛ عرض التقدّم
entry-have-agent-fix-map = جعل وكيل يصلح الخريطة
entry-update-map-was-added = أُضيف العنصر «تحديث الخريطة» إلى قائمة الأعمال؛ وهو لا يغيّر إلا هذه الخطوات التي لا تطابق الكود.
entry-more =
    {""}
    …و{ $shown } أخرى
entry-see-which-ones = عرض أيها
entry-match-code = { $count ->
    [zero] { $count } مواضع في الخريطة لا تطابق
    [one] موضع واحد في الخريطة لا يطابق
    [two] موضعان في الخريطة لا يطابقان
    [few] { $count } مواضع في الخريطة لا تطابق
    [many] { $count } موضعًا في الخريطة لا يطابق
   *[other] { $count } موضع في الخريطة لا يطابق
} الكود
entry-usually-function-was-renamed = غالبًا أُعيدت تسمية دالة أو نُقلت إلى ملف آخر أو حُذفت. اجعل وكيلًا يغيّر هذه الخطوات فقط؛ وعند الانتهاء يعود تحديثًا للخريطة لتراجعه.

## Sample project
sample-sample-project-click-try = هذا مشروع نموذجي؛ انقر وجرّب ما تشاء. سيُفتح كما كان في المرة القادمة.
sample-sample-project-couldn-t = تعذّر فتح المشروع النموذجي: { $message }

## Activity
activity-can-t-read-task = تعذّرت قراءة خريطة المهمة: { $message }
activity-window-has-closed-open = أُغلقت هذه النافذة؛ افتحها مرة أخرى.
activity-changed-functions-not-on = دوال متغيرة ليست على الخريطة
activity-no-changed-functions-are = لا دوال متغيرة خارج الخريطة الآن.
activity-put-each-function-into = ضع كل دالة في خطوة، أو قل إنها لا تنتمي إلى أي خطوة. تُكتب النتيجة في خريطة المهمة وتُدمج مع التسليم.
activity-no-open-questions-map = لا أسئلة مفتوحة ولا اقتراحات خريطة ولا دوال تُوضع.
activity-task-s-own-map = خريطة هذه المهمة الخاصة
activity-current-project-s-map = خريطة المشروع الحالي
activity-checking-current-content = جارٍ التحقق من المحتوى الحالي…
activity-read-only = للقراءة فقط
activity-waiting-for-your-answer = بانتظار إجابتك
activity-asked = سأل { $agent } · { $join }
activity-write-your-own-answer = اكتب إجابتك الخاصة
activity-waiting-for-approval = بانتظار الاعتماد
activity-reading-map-proposal = جارٍ قراءة خريطة الاقتراح…
activity-for-now-can-only = يمكن الآن رؤيته فقط، لا اعتماده.
activity-approved = معتمد
activity-rejected = مرفوض
activity-state = الحالة { $kind }
activity-s-in-do-list = هو في قائمة الأعمال.
activity-add-do-list-again = إضافته إلى قائمة الأعمال مرة أخرى
activity-choose-where-belongs = اختر أين تنتمي…
activity-belongs-no-step = لا تنتمي إلى أي خطوة
activity-where-belongs = أين تنتمي { $code }
activity-confirm = تأكيد
activity-confirm-where-belongs = تأكيد أين تنتمي { $code }
activity-confirm-belongs-no-step = تأكيد أنها لا تنتمي إلى أي خطوة؟
activity-once-confirmed-map-stops = بعد التأكيد لن تطلب الخريطة وضع هذه الدالة بعد الآن.
activity-worth-look = يستحق النظر

## Roles and agents
team-new-dispatches-use-these = تستخدم الإسنادات الجديدة هذه الإعدادات أولًا. يمكنك تغييرها لاحقًا في مراجعة الإسناد؛ ولا تتأثر المهام المجمّدة بالفعل.
team-restore-default = استعادة الافتراضي
team-go-back-map-s = العودة إلى إعدادات الخريطة
team-restore-default-2 = { $name }: استعادة الافتراضي
team-couldn-t-read-activity = تعذّرت قراءة النشاط: { $message }
team-refresh = تحديث
team-workspace-has-no-agent = لا نشاط للوكلاء في مساحة العمل هذه بعد.
team-task = المهمة «{ $of }»
team-steps = الخطوات{"  "}
team-actual-model-can-t = النموذج الفعلي  يتعذّر التحقق منه
team-model-agent-reports = النموذج الذي يذكره الوكيل  { $reportedModel }
team-model-configured = النموذج المضبوط  { $configuredModel }
team-unverified = لم يُتحقق منه

## Activity
activity-unknown-source = مصدر غير معروف

## Map updates
mapupdate-copied-order-for-agent = نُسخ الطلب للوكيل. عندما يسلّم الوكيل تغييراته، تظهر واحدًا تلو الآخر فوق الخريطة، وتقرر أنت ما تُبقيه.
mapupdate-map-update-agent-handed = تحديث الخريطة الذي سلّمه الوكيل لم ينجح في الفحص
mapupdate-drop = تجاهله
mapupdate-delete-map-update-map = حذف تحديث الخريطة هذا؛ تبقى الخريطة كما هي
mapupdate-agent-handed-in-map = سلّم الوكيل تحديثًا للخريطة: { $count ->
    [zero] { $count } تغييرات
    [one] تغيير واحد
    [two] تغييران
    [few] { $count } تغييرات
    [many] { $count } تغييرًا
   *[other] { $count } تغيير
}
mapupdate-look-before-deciding-which = اطّلع قبل أن تقرر ما تُبقيه؛ وما لا تقبله لن يمس الخريطة. وبعد القبول يجب أن تنجح الخريطة في الفحص.
mapupdate-be-accepted = لا يمكن قبول { $count }: { $refused }
mapupdate-go-through-them = المرور عليها واحدًا واحدًا
mapupdate-accept-all = قبول الكل
mapupdate-accept-every-change = قبول كل التغييرات
mapupdate-drop-all = تجاهل الكل
mapupdate-keep-none-them-map = عدم إبقاء أي منها؛ تبقى الخريطة كما هي
mapupdate-map-update = تحديث الخريطة
mapupdate-all-map-updates-are = عولجت كل تحديثات الخريطة.
mapupdate-agent-withdrew-map-update = سحب الوكيل تحديث الخريطة هذا.
mapupdate-none = (لا شيء)
mapupdate-before = قبل
mapupdate-after = بعد
mapupdate-accept = قبول
mapupdate-accept-2 = قبول: { $title }
mapupdate-drop-2 = تجاهل
mapupdate-drop-3 = تجاهل: { $title }

## Drilling in
drillin-lines = الأسطر { $int }–{ $int2 }
drillin-line = السطر { $int }
drillin-reply-being-written-ask = يُكتب رد الآن. اسأل عن هذه الدالة بعد انتهائه أو إيقافه.
drillin-about-function = عن الدالة { $str } ({ $str2 } { $lines }):{" "}
drillin-copied-change-order-for = نُسخ طلب التغيير لـ { $str }؛ الصقه لوكيلك.
drillin-function-isn-t-in = هذه الدالة ليست في أي خطوة من الخريطة، فلا يمكن إدخالها في قائمة الأعمال؛ انسخ طلب التغيير وسلّمه إلى وكيل مباشرة.
drillin-function = الدالة { $str } ({ $str2 } { $lines }): { $note }
drillin-added-do-list = أُضيف إلى قائمة الأعمال.
drillin-path-too-long-click = هذا المسار طويل جدًا. انقر شريط المسار للعودة إلى مستوى سابق، ثم انزل من جديد.
drillin-file-can-t-be = تعذّر العثور على هذا الملف؛ ربما نُقل.

## Drafts
draft-aside-tests = الاختبارات
draft-aside-examples = الأمثلة
draft-aside-others = كود من جهات خارجية
draft-aside-docs = الوثائق
draft-aside-generated = الكود المولّد
draft-aside-build = برامج البناء النصية
draft-left-root = (المجلد الجذر للمستودع)
draft-unreadable-root = المجلد الجذر للمستودع
draft-whole-map-marked-as = عُلِّمت الخريطة كلها بأنها رُوجعت ولم تعد معلَّمة كمسودة.
draft-stages-marked-as-reviewed = عُلِّمت الأقسام { $join } بأنها رُوجعت.
draft-map-s-steps-reach = تصل خطوات الخريطة إلى { $covered } من أصل { $files } من ملفات المصدر الخاصة بالمشروع ({ $files2 }٪)، باستثناء الاختبارات والأمثلة ومكتبات الجهات الخارجية.{" "}
draft-not-reviewed-yet = { $count ->
    [zero] لا أقسام بلا مراجعة.
    [one] قسم واحد لم يُراجَع بعد.
    [two] قسمان لم يُراجعا بعد.
    [few] { $count } أقسام لم تُراجَع بعد.
    [many] { $count } قسمًا لم يُراجَع بعد.
   *[other] { $count } قسم لم يُراجَع بعد.
}{" "}
draft-draft-worked-out-from = مسودة: مستنتجة من الكود، لم تُراجَع بعد
draft-open-step-see-its = { $left }{ $reach }افتح خطوة لترى دوالها ومصدرها.
draft-where-doesn-t-reach = ما لا تصل إليه
draft-see-which-code-map = رؤية الكود الذي لا تصل إليه الخريطة، وما تُرك خارجها كاختبارات وأمثلة
draft-have-agent-improve = جعل وكيل يحسّنها
draft-copy-order-for-your = نسخ طلب لوكيلك: تسمية الأشياء وكتابة الأوصاف وضبط الأقسام؛ وكل تغيير يعود إليك لتراجعه
draft-all-reviewed = رُوجعت كلها
draft-mark-whole-map-as = تعليم الخريطة كلها بأنها رُوجعت؛ ولم تعد معلَّمة كمسودة
draft-about-draft = عن المسودة
draft-map-s-steps-reach-2 = تصل خطوات الخريطة إلى كل ملفات المصدر.
draft-files-calls-don-t = ملفات لا تصل إليها الاستدعاءات
draft-text = { $dir } · { $files ->
    [zero] { $files } ملفات
    [one] ملف واحد
    [two] ملفان
    [few] { $files } ملفات
    [many] { $files } ملفًا
   *[other] { $files } ملف
}
draft-not-listed = { $count } مجلدات أخرى غير مذكورة.
draft-not-drawn-into-map = لم يُرسم في الخريطة
draft-text-2 = { $why }: { $files ->
    [zero] { $files } ملفات
    [one] ملف واحد ({ $files })
    [two] ملفان ({ $files })
    [few] { $files } ملفات
    [many] { $files } ملفًا
   *[other] { $files } ملف
}
draft-draw-them-in-add = لرسمها، أضف خطوات إلى الخريطة، أو اجعل وكيلًا يحسّن الخريطة.
draft-place = { $name } في { $top }
draft-inventory = يستند الحساب إلى قائمة ملفات المصدر. من بين { $indexed } ملفًا تحتوي على دوال، تعرض الخطوات { $anchored } منها ويمكن الوصول إلى { $via } أخرى عبر الاستدعاءات المباشرة.
draft-without-functions = ملفات بلا دوال مفهرسة ({ $count })
draft-unreached-functions = ملفات تحتوي على دوال خارج مسارات الاستدعاء ({ $count })
draft-reach-counts = تبيّن النسبة حصة الملفات التي تصل إليها خطوات الخريطة من مجموع ملفات المصدر الخاصة بالمشروع التي تعرّف دوال. وتُستثنى الاختبارات والأمثلة ومكتبات الجهات الخارجية والوثائق والكود المولّد وبرامج البناء النصية والملفات التي تعذّرت قراءتها.
draft-unreadable-in = { $top } · { $count ->
    [zero] { $count } ملفات
    [one] ملف واحد
    [two] ملفان
    [few] { $count } ملفات
    [many] { $count } ملفًا
   *[other] { $count } ملف
}
draft-unreadable = { $count ->
    [zero] لم تُتخطَّ أي ملفات.
    [one] تعذّرت قراءة ملف واحد فتُخطّي.
    [two] تعذّرت قراءة ملفين فتُخطّيا.
    [few] تعذّرت قراءة { $count } ملفات فتُخطّيت.
    [many] تعذّرت قراءة { $count } ملفًا فتُخطّيت.
   *[other] تعذّرت قراءة { $count } ملف فتُخطّيت.
} والملفات التي تعذّرت قراءتها لا تدخل في الحساب ({ $where }).{" "}
draft-unreadable-title = ملفات تعذّرت قراءتها
draft-unreadable-why = يتوقف قارئ الكود عند هذه الملفات، لذا لا تتضمنها الخريطة الآن. لم تتغيّر الملفات نفسها.

## Background service
hostui-draft-still-running = لا يزال إعداد مسودة خريطة { $name } جاريًا
hostui-closing-stops-draft = يؤدي الإغلاق إلى إيقاف إعداد المسودة. لن تُحفظ الخريطة غير المكتملة.
hostui-copied = نُسخ
hostui-checked = تم التحقق { $fromUnixTimeMilliseconds }
hostui-not-checked-yet = لم يُتحقق بعد
hostui-click-check-again = انقر للتحقق مرة أخرى
hostui-check-again = { $text }، التحقق مرة أخرى
hostui-can-t-watch-agent = تعذّرت مراقبة نشاط الوكلاء؛ لكنه يُحدَّث عند عودتك إلى النافذة: { $message }
hostui-added-do-list-in = أُضيف إلى قائمة الأعمال ({ $host ->
    [zero] { $host } عناصر
    [one] عنصر واحد
    [two] عنصران
    [few] { $host } عناصر
    [many] { $host } عنصرًا
   *[other] { $host } عنصر
} إجمالًا).
hostui-reply-being-written-ask = يُكتب رد الآن. اسأل عن المحدد أو قدّم متطلبًا بعد انتهائه أو إيقافه.
hostui-nothing-waiting-for-you = لا شيء بانتظارك
hostui-when-something-needs-your = عندما يحتاج شيء إلى قرارك، يظهر هنا.
hostui-still-running = { $count ->
    [zero] لا مهام قيد التشغيل
    [one] مهمة واحدة لا تزال قيد التشغيل
    [two] مهمتان لا تزالان قيد التشغيل
    [few] { $count } مهام لا تزال قيد التشغيل
    [many] { $count } مهمةً لا تزال قيد التشغيل
   *[other] { $count } مهمة لا تزال قيد التشغيل
}
hostui-reply-still-being-written = لا يزال رد قيد الكتابة
hostui-close-anyway = { $what }؛ الإغلاق على أي حال؟
hostui-closing-stops-agents-first = الإغلاق يوقف الوكلاء أولًا. تُحفظ ملفات المهام والتغييرات التي جرت؛ ويمكنك بدء جولة جديدة لاحقًا للمتابعة.
hostui-stop-close = الإيقاف والإغلاق

## Flow
flow-requirement = { $id } { $title }، المتطلب: { $reqText }
flow-text = { $count ->
    [zero] { $count } أسئلة
    [one] سؤال واحد
    [two] سؤالان
    [few] { $count } أسئلة
    [many] { $count } سؤالًا
   *[other] { $count } سؤال
}
flow-tests-expired-code-changed = الاختبارات غير محدّثة: تغيّر الكود، فلا تُحسب النتائج القديمة نجاحًا
flow-tests-failed-some-bound = فشلت الاختبارات: فشلت بعض الاختبارات المرتبطة أو انتهت بخطأ
flow-tests-passed-all-bound = نجحت الاختبارات: كل الاختبارات المرتبطة تنجح على الكود الحالي
flow-parallel = متوازية
flow-hands-out = تسلّم { $handoff }
flow-off-main-path = {" "}(خارج المسار الرئيسي)

## Selection
selection-ask-about-selection-read = السؤال عن المحدد؛ للقراءة فقط، ولا تُنشأ مهمة
selection-raise-requirement = تقديم متطلب
selection-raise-requirement-about-selection = تقديم متطلب عن المحدد؛ ويعود الوكيل بخطة يمكنك إسنادها
selection-add-do-list-ctrl = إضافة إلى قائمة الأعمال (Ctrl+Enter)
selection-copy-change-order-ctrl = نسخ طلب التغيير (Ctrl+C)
selection-clear-selection = مسح التحديد
selection-actions-on-selection = إجراءات على المحدد
selection-trace = تتبع { $text }

## Activity strip
strip-task-activity = نشاط المهام
strip-background-service-disconnected = انقطع اتصال الخدمة الخلفية
strip-reconnect = إعادة الاتصال
strip-reconnect-then-check-tasks = إعادة الاتصال ثم التحقق من حالة المهام
strip-stop-keep = الإيقاف مع الإبقاء
strip-stop-round-changes-so = إيقاف هذه الجولة؛ تُحفظ التغييرات التي جرت
strip-running = { $count ->
    [zero] لا مهام قيد التشغيل
    [one] مهمة واحدة قيد التشغيل
    [two] مهمتان قيد التشغيل
    [few] { $count } مهام قيد التشغيل
    [many] { $count } مهمةً قيد التشغيل
   *[other] { $count } مهمة قيد التشغيل
}
strip-waiting-for-you = { $count ->
    [zero] لا مهام بانتظارك
    [one] مهمة واحدة بانتظارك
    [two] مهمتان بانتظارك
    [few] { $count } مهام بانتظارك
    [many] { $count } مهمةً بانتظارك
   *[other] { $count } مهمة بانتظارك
}
strip-switch-task = { $text }، تبديل المهمة

## Engine
engine-installation-incomplete-archmap-exe = التثبيت ناقص: coevon.exe غير موجود. أعد التثبيت.
engine-reading-map-failed-engine = فشلت قراءة الخريطة: لم يُرجع المحرك شيئًا.
engine-map-data-can-t = تعذّرت قراءة بيانات الخريطة: { $message }
engine-map-switched = بُدّلت الخريطة؛ افتحها مرة أخرى.
engine-unknown-map-edit = تعديل خريطة غير معروف
engine-open-map-workspace-question = افتح أولًا خريطة مساحة العمل التي فيها السؤال.
engine-open-map-workspace-proposal = افتح أولًا خريطة مساحة العمل التي فيها الاقتراح.
engine-map-file-not-found = ملف الخريطة غير موجود: { $mapPath }
engine-map-engine-can-t = لا يمكن تشغيل محرك الخريطة.
engine-map-operation-failed-exit = فشلت عملية الخريطة (رمز الخروج { $exitCode })

## Background service link
host-installation-incomplete-archmap-host = التثبيت ناقص: coevon-host.exe غير موجود. أعد التثبيت.
host-background-service-can-t = لا يمكن تشغيل الخدمة الخلفية. أغلق النافذة وافتحها مرة أخرى؛ وإن لم يُجدِ ذلك فأعد التثبيت.
host-background-service-isn-t = الخدمة الخلفية لا تستجيب. أغلق النافذة وافتحها مرة أخرى.
host-window-background-service-are = إصدار النافذة يختلف عن إصدار الخدمة الخلفية. أعد التثبيت.
host-background-service-quit-as = توقفت الخدمة الخلفية فور بدئها. أغلق النافذة وافتحها مرة أخرى؛ وإن لم يُجدِ ذلك فأعد التثبيت.
host-background-service-disconnected-s = انقطع اتصال الخدمة الخلفية؛ لا يُعرف هل تمت هذه الخطوة. أعد الاتصال ثم تحقق من حالة المهمة.
host-background-service-quit = توقفت الخدمة الخلفية: { $detail }
host-background-service-quit-2 = توقفت الخدمة الخلفية.
host-background-service-isn-t-2 = الخدمة الخلفية غير متصلة؛ أعد الاتصال.
host-background-service-disconnected-so = انقطع اتصال الخدمة الخلفية، فلم تُرسل هذه الخطوة. أعد الاتصال وحاول مرة أخرى.

## Changes view
diff-previous-page-changes = صفحة التغييرات السابقة
diff-next-page-changes = صفحة التغييرات التالية
diff-only-first-48-kib = لا يُعرض إلا أول 48 كيلوبايت من التغييرات. اطّلع على الكل في VS Code.
diff-from-line = من السطر { $value }
diff-new-file = {" "}(ملف جديد)
diff-deleted = {" "}(محذوف)
diff-was = {" "}(كان { $line })
diff-binary-file-content-not = ملف ثنائي، لا يُعرض محتواه

## Rich text
markdown-long-so-only-first = المحتوى طويل، فلا يُعرض إلا أول { $maxLines } سطرًا. انسخ الأصل لرؤيته كله.
markdown-image-not-loaded = [صورة: { $alt }، لم تُحمَّل]
markdown-text = { $text } ({ $target })
markdown-open-link-in-browser = فتح هذا الرابط في المتصفح؟
markdown-copy-code = نسخ الكود
markdown-code-copied = نُسخ الكود

## Waiting for you
decisions-task = مهمة
decisions-agent-question = سؤال من وكيل
decisions-map-proposal = اقتراح للخريطة
decisions-plan = خطة
decisions-limit-reached = بُلغ الحد
decisions-deal-with = بحاجة إلى معالجة
decisions-involves = يشمل{" "}
decisions-more = {" "}و{ $count } أخرى

## Tags
tags-pinned = مثبّت
tags-open = مفتوح
tags-closed = مطوي
tags-alt = { $open } (Alt+{ $index })
tags-close = طي
tags-open-2 = فتح
tags-unpin = إلغاء تثبيت { $name }
tags-pin-so-stays-open = تثبيت { $name } ليبقى مفتوحًا عند فتح علامات تبويب أخرى

## Notifications
notify-waiting-for-you-new = بانتظارك: { $count } جديدة، و{ $count2 } إجمالًا
notify-waiting-for-you = بانتظارك: { $count ->
    [zero] { $count } عناصر
    [one] عنصر واحد
    [two] عنصران
    [few] { $count } عناصر
    [many] { $count } عنصرًا
   *[other] { $count } عنصر
}
notify-waiting-for-you-nothing = بانتظارك: لا شيء
notify-something-new-waiting-for = شيء جديد ينتظر قرارك ({ $count } إجمالًا)
notify-new-things-are-waiting = { $count } أشياء جديدة تنتظر قرارك ({ $count2 } إجمالًا)
notify-open-archmap-see = افتح Coevon لتراه

## Tips
tips-click-step-try = انقر على خطوة لتجرّب
tips-right-pane-says-what = تقول اللوحة الجانبية ما تفعله، وأين كودها، وإلى أين يصل تغييرها.
tips-once-selected = بعد التحديد
tips-you-can-ask-what = يمكنك أن تسأل عمّا تفعله، أو أن تقدّم متطلب عمل لها.

## App
app-something-went-wrong-in = حدث خطأ في النافذة؛ المهام لم تتأثر. السبب مسجل في السجل ويمكنك المتابعة؛ وإن تكرر فأعد تشغيل Coevon

## Pane splitter
splitter-resize-right-pane = تغيير عرض اللوحة الجانبية

## Rich text
markdown-no-description = بلا وصف

## Words named in XAML
pane-chat = المحادثة والخطط
pane-close = إغلاق اللوحة الجانبية
pane-close-tip = إغلاق اللوحة الجانبية (Ctrl+I)
zoom-out = تصغير
zoom-out-tip = تصغير (-)
zoom-fit-tip = الملاءمة للنافذة (0)
zoom-in = تكبير
zoom-in-tip = تكبير (+)
flow-answer-tip = افتح للإجابة
flow-changed-tip = في هذه الخطوة تغييرات غير مودَعة في مساحة العمل
modules-tab = الوحدات
modules-kind-environment-variable = متغيرات البيئة
modules-kind-external-http = HTTP خارجي
modules-kind-external-address = عناوين خارجية
modules-kind-external-service = خدمات خارجية
modules-kind-http-client = عملاء HTTP
modules-kind-public-interface = واجهات خارجية
modules-kind-http-service = خدمات HTTP
modules-kind-database = قواعد بيانات
modules-kind-database-table = جداول قاعدة البيانات
modules-kind-data = البيانات
modules-kind-peripheral = الأجهزة الطرفية
modules-kind-host-extension = نقاط توسيع المضيف
modules-kind-mcp = خوادم MCP
modules-kind-cli = نقاط دخول سطر الأوامر
modules-kind-script = البرامج النصية
modules-kind-workflow = سير عمل التطوير
modules-kind-plugin-entry = نقاط دخول الإضافات
modules-kind-device-tree = عقد شجرة الأجهزة
modules-kind-service = الخدمات
modules-kind-process = العمليات
modules-kind-background = سياقات الخلفية
modules-kind-extension-context = سياقات الإضافات
modules-kind-content-script = برامج المحتوى النصية
modules-kind-extension-page = صفحات الإضافات
modules-kind-browser-api = واجهات برمجة المتصفح
modules-kind-host-api = واجهات برمجة المضيف
modules-kind-site-access = الوصول إلى المواقع
modules-kind-command = الأوامر
modules-kind-extension-host = مضيفات الإضافات
modules-kind-view = طرق العرض
modules-kind-custom-editor = المحررات المخصصة
modules-kind-settings = الإعدادات
modules-kind-config = التهيئة
modules-kind-language = اللغات
modules-kind-shortcut = اختصارات لوحة المفاتيح
modules-kind-plugin-class = الفئات الرئيسية للإضافات
modules-kind-main-thread = الخيط الرئيسي
modules-kind-ui = واجهة المستخدم
modules-kind-agent-extension = إضافات الوكلاء
modules-kind-slash-command = أوامر الشرطة المائلة
modules-kind-subagent = الوكلاء الفرعيون
modules-kind-hook = نقاط الربط
modules-kind-clock = الساعات
modules-kind-system = النظام
modules-kind-interrupt-controller = متحكمات المقاطعات
modules-kind-serial = المنافذ التسلسلية
modules-kind-flash = ذاكرة فلاش خارجية
modules-kind-storage = التخزين
modules-kind-timer = المؤقتات
modules-kind-ethernet = إيثرنت
modules-kind-memory-card = بطاقات الذاكرة
modules-kind-external-memory = الذاكرة الخارجية
modules-kind-audio = الصوت
modules-kind-display = العرض
modules-kind-camera = الكاميرات
modules-kind-watchdog = مؤقتات المراقبة
modules-kind-rtc = ساعات الوقت الحقيقي
modules-kind-compute = وحدات الحوسبة
modules-kind-middleware = البرمجيات الوسيطة
modules-kind-debug-timebase = التصحيح والقاعدة الزمنية
modules-pins-tab = جدول الأطراف
modules-attach-evidence = إرفاق دليل
modules-attach-evidence-tip = إرفاق سجل أو تتبع استدعاءات أو التقاط تسلسلي أو CAN بالوحدة المحددة
modules-add-module-tip = كتابة وحدة واجهة في الخريطة يدويًا
modules-evidence-tip = حدّد وحدة لترى أدلتها أدناه وفي لوحة الخصائص
modules-pin = الطرف
modules-signal = الإشارة
modules-mode = الوضع
modules-module = الوحدة
modules-none-yet = لا وحدات واجهات بعد
modules-none-said = تُذكر هنا الأجهزة الطرفية والخدمات الخارجية وقواعد البيانات التي يتعامل معها البرنامج. يمكنك إضافة واحدة يدويًا أولًا.

## How a step relates to a module (the map's own words)
how-receive = تستقبل
how-read = تقرأ
how-write = تكتب
how-configure = تهيّئ
how-use = تستخدم
how-interrupt = مقاطعة

## Next steps
guide-stopping-waiting-for-wrap = جارٍ الإيقاف؛ بانتظار الانتهاء
guide-wait-for-finish-you = انتظر حتى ينتهي؛ ويمكنك إيقافه عند الحاجة
guide-wait-for-step-finish = انتظر حتى تنتهي هذه الخطوة
guide-activity-log-follows-every = سجل النشاط يتابع كل إجراء. لا يمكن تغيير المهمة أثناء تشغيلها.
guide-first-check-run-didn = تحقق أولًا من عملية التشغيل التي لم تنتهِ بشكل طبيعي
guide-program-running-has-quit = توقف البرنامج الذي كان يشغّلها، فقد تحوي شجرة العمل عملًا غير مكتمل. بعد التحقق، قرّر هل تبدأ جولة جديدة.
guide-you-can-start = يمكنك بدء { $after }
guide-once-started-agent-can = يعمل الذكاء الاصطناعي في نسخة منفصلة. تمنع التغييرات غير المصرح بها الدمج. يمكنك التوقف مع الاحتفاظ بالتغييرات.
guide-next-start = التالي: بدء { $after }
guide-choose-phase-then-start = اختر هذه المرحلة، ثم ابدأ التنفيذ.
guide-review = مراجعة { $after }
guide-look-at-red-lines = انظر أولًا إلى الخطوط الحمراء ومذكرة التسليم والتغييرات، ثم راجع.
guide-next-review = التالي: مراجعة { $after }
guide-choose-phase-then-review = اختر هذه المرحلة، ثم راجع.
guide-write-reason-start-new = كتابة السبب وبدء جولة جديدة
guide-after-stopping-round-can = بعد الإيقاف لا يمكن متابعة الجولة من حيث كانت؛ وتُحفظ تغييرات شجرة العمل.
guide-see-why-was-sent = معرفة سبب الإعادة وبدء جولة جديدة
guide-review-evidence-says-what = تذكر أدلة المراجعة ما الذي لم ينجح. قل ما الذي يجب تغييره، ثم ابدأ جولة جديدة.
guide-review-what-will-be = مراجعة ما سيُدمج
guide-every-phase-passed-review = اجتازت كل المراحل المراجعة. قبل الدمج يُعاد التحقق من الإيصال؛ ولا يُودَع شيء قبل تأكيدك.
guide-nothing-committed-target-branch = لا يُودَع شيء ولا يتغير الفرع الهدف قبل تأكيدك.
guide-deal-with-reason-then = معالجة السبب ثم المراجعة مرة أخرى
guide-not-merged-into-target = لم يُدمج في الفرع الهدف بعد. بعد معالجة الأسباب أدناه يمكنك مراجعة المحتوى نفسه وتأكيده مرة أخرى.
guide-see-what-was-found = رؤية ما وُجد خاطئًا بعد الدمج
guide-code-already-on-target = الكود موجود في الفرع الهدف بالفعل. اطّلع على السبب وعالجه قريبًا.
guide-nothing-for-you-do = لا شيء عليك فعله
guide-revert-has-been-checked = تم التحقق من التراجع؛ ويمكنك مراجعته في سجل النشاط.
guide-records-evidence-are-kept = تُحفظ السجلات والأدلة؛ ويمكنك مراجعتها في أي وقت.

## Activity log
tl-service = الخدمة
tl-action-background-service-recorded = إجراء سجّلته الخدمة الخلفية
tl-actual-changes-background-service = التغييرات الفعلية التي تحققت منها الخدمة الخلفية بـ Git
tl-compiler = المترجم
tl-what-compiler-reported = ما أفاد به المترجم
tl-action-you-confirmed = إجراء أكدته أنت
tl-agent-says = بحسب الوكيل
tl-what-agent-said-about = ما قاله الوكيل عن نفسه؛ لم تتحقق منه الخدمة الخلفية
tl-unnamed-action = إجراء بلا اسم
tl-running-command = جارٍ تنفيذ أمر
tl-ran-command = نُفّذ أمر
tl-changing-files = جارٍ تغيير ملفات
tl-calling-tool = جارٍ استدعاء أداة
tl-called-tool = استُدعيت أداة
tl-used-tool = استُخدمت أداة
tl-searching-web = جارٍ البحث في الويب
tl-searched-web = تم البحث في الويب
tl-model-working = النموذج يعمل
tl-tool-request-blocked = حُظر طلب أداة
tl-refused = مرفوض
tl-succeeded = نجح
tl-failed-exit-code = فشل · رمز الخروج { $code }
tl-run-s-usage = استهلاك هذا التشغيل
tl-limit-reached-round-stopped = بُلغ الحد؛ توقفت هذه الجولة
tl-round-s-phase-limits = حُدّثت حدود مراحل هذه الجولة
tl-dispatch-confirmed-scope-prompts = تأكد الإسناد؛ وجُمّد النطاق والموجّهات
tl-required-test-command-saved = حُفظ أمر الاختبار المطلوب
tl-implementation-started = بدأ التنفيذ
tl-checked-changed = تم التحقق: تغيّر { $files_count ->
    [zero] { $files_count } ملفات
    [one] ملف واحد
    [two] ملفان
    [few] { $files_count } ملفات
    [many] { $files_count } ملفًا
   *[other] { $files_count } ملف
}
tl-phase-delivered = سُلّمت المرحلة
tl-review-done = انتهت المراجعة
tl-review-interrupted = انقطعت المراجعة
tl-required-test-started = بدأ الاختبار المطلوب
tl-required-test-finished = انتهى الاختبار المطلوب
tl-didn-t-pass-exit = لم ينجح · رمز الخروج { $code }
tl-no-result = لا نتيجة
tl-required-test-expired = الاختبار المطلوب غير محدّث
tl-required-test-interrupted = انقطع الاختبار المطلوب
tl-review-results-confirmed = تأكدت نتائج المراجعة
tl-ready-merge = جاهز للدمج
tl-item = البند { $as_str }: { $as_str2 }
tl-per-item-sign-off = سُجّلت أسباب الاعتماد بندًا بندًا
tl-task-stopped-worktree-kept = توقفت المهمة؛ وحُفظت شجرة العمل
tl-last-run-didn-t = لم ينتهِ آخر تشغيل بشكل طبيعي
tl-phase-handed-over = سُلّمت المرحلة إلى { $to }
tl-external-tracker-references-updated = حُدّثت مراجع المتتبع الخارجي
tl-actual-model = النموذج الفعلي
tl-claimed-steps = تولّى خطوات
tl-reported-progress = أبلغ عن تقدّم
tl-asked-question = طرح سؤالًا
tl-proposed-map-change = اقترح تغييرًا في الخريطة
tl-sent-report = أرسل تقريرًا
tl-checkpoint-recorded = سُجّلت نقطة تحقق
tl-merge-confirmed = تأكد الدمج
tl-reverting-merge-confirmed = تأكد التراجع عن الدمج
tl-merge-reverted = تم التراجع عن الدمج
tl-revert-refused = رُفض التراجع
tl-revert-record-not-verified = سجل تراجع لم يُتحقق منه
tl-merged-into-target-branch = دُمج في الفرع الهدف
tl-merged-check-afterwards-found = دُمج؛ ووجد التحقق اللاحق مشكلة
tl-needs-attention = يحتاج اهتمامًا
tl-external-map-updated = حُدّثت الخريطة الخارجية
tl-applied = طُبّق
tl-task-committed-not-merged = أُودعت المهمة؛ ولم تُدمج في الفرع الهدف بعد
tl-waiting-merge = بانتظار الدمج
tl-merge-refused = رُفض الدمج
tl-s = { $ms }.{ $ms2 } ث
tl-min-s = { $minutes } د { $ms } ث

## Service calls
calls-do-item-has-changed = تغيّر عنصر قائمة الأعمال هذا؛ تحقق منه قبل المتابعة.
calls-map-was-switched-refresh = بُدّلت الخريطة؛ حدّث النشاط.
calls-map-s-activity-list = قائمة نشاط الخريطة ناقصة؛ أعد قراءتها.
calls-map-being-made-for = انتظر حتى يكتمل إعداد المسودة الحالية أو يتوقف قبل بدء مسودة أخرى.
calls-repository-isn-t-in = هذا المستودع ليس في مجموعة المستودعات، أو ليس على هذا الحاسوب
calls-added-from = أُضيفت { $step } من { $repo }
calls-changed-how-used = تغيّرت طريقة استخدام { $step }
calls-repository-isn-t-in-2 = هذا المستودع ليس في مجموعة المستودعات، أو ليس على هذا الحاسوب.
calls-path-too-long-go = هذا المسار طويل جدًا؛ عُد إلى الخريطة وادخل من جديد.
calls-record-has-no-source = لا موضع مصدر يمكن فتحه لهذا السجل.
calls-only-items-business-plan = لا تُضاف الملفات إلا إلى عناصر خطة عمل.
calls-dispatch-review-sheet-has = أُغلقت ورقة مراجعة الإسناد.
calls-role-can-t-be = تعذّر العثور على هذا الدور.
calls-role-s-settings-can = تعذّر العثور على إعدادات هذا الدور.
calls-phase-depends-on-isn = المرحلة التي يعتمد عليها غير صالحة.
calls-enter-test-name = أدخل اسم الاختبار.
calls-review-sheet-changed-before = تغيّرت ورقة المراجعة قبل تأكيدك؛ تحقق منها مرة أخرى.
calls-project-s-roles-are = حُفظت أدوار المشروع.
calls-choose-codex-claude-or = اختر Codex أو Claude أو Gemini.
calls-step-no-longer-on = لم تعد هذه الخطوة على الخريطة.
calls-choose-task-first = اختر مهمة أولًا.
calls-task-or-round-has = تغيّرت المهمة أو الجولة؛ تحقق قبل المتابعة.
calls-enter-review-reason = أدخل سبب المراجعة.
calls-what-will-be-merged = تغيّر ما سيُدمج؛ راجعه مرة أخرى.
calls-enter-message = أدخل الرسالة.
calls-confirm-external-map-s = أكّد تحديث الخريطة الخارجية أولًا.

## Chat (service)
hchat-looking-up-client-s = جارٍ البحث في قائمة نماذج العميل…
hchat-model-list-connection-closed = أُغلق الاتصال بقائمة النماذج
hchat-model-list = قائمة نماذج { $provider }: { $e }
hchat-model-connection-closed = أُغلق الاتصال بالنموذج
hchat-plan-can-t-go =
    {""}
    {""}
    لا يمكن نقل الخطة إلى الإسناد: { $e }
hchat-file-must-be-inside = يجب أن يكون @ملف داخل المشروع.
hchat-file-can-t-be = تعذّر العثور على الملف أو قراءته.
hchat-project-folder-can-t = تعذّرت قراءة مجلد المشروع.
hchat-file-isn-t-in = الملف ليس ضمن المشروع.
hchat-no-permission-read = لا إذن بقراءته.
hchat-attachment-s-size-can = تعذّرت معرفة حجم المرفق.
hchat-attachment-bytes-over-64 = حجم المرفق { $size } بايت، وهو يتجاوز حد 64 كيلوبايت.
hchat-attachment-must-be-utf = يجب أن يكون المرفق نصًّا بترميز UTF-8 لا يتجاوز 64 كيلوبايت.
hchat-conversation-already-running = هناك محادثة جارية بالفعل.
hchat-open-map = فتح خريطة
hchat-enter-question-actual-model = أدخل السؤال والمعرّف الفعلي للنموذج.
hchat-unknown-agent = وكيل غير معروف
hchat-version-plan-doesn-t = هذا الإصدار من الخطة غير موجود.
hchat-there-s-newer-version = يوجد إصدار أحدث من الخطة؛ أبدِ رأيك فيه.
hchat-there-s-newer-version-2 = يوجد إصدار أحدث من الخطة؛ استخدمه.
hchat-version-has-no-business = لا توجد خطة عمل في هذا الإصدار.
hchat-plan-has-no-such = لا يوجد هذا البند في الخطة.
hchat-plan-s-record-has = تغيّر سجل الخطة؛ احذف العنصر القديم من قائمة الأعمال ثم أضفه من جديد.
hchat-linked-existing-do-item = رُبط بالعنصر الموجود في قائمة الأعمال · { $title }
hchat-already-in-do-list = «{ $title }» موجود بالفعل في قائمة الأعمال.
hchat-added-do-list = أُضيف إلى قائمة الأعمال · { $step }
hchat-for-business-plan-add = في خطة العمل، أضف كل بند إلى قائمة الأعمال من «التفصيل التقني».
hchat-round-was-question-there = كانت هذه الجولة سؤالًا؛ لا توجد خطة لنقلها إلى قائمة الأعمال.
hchat-plan-isn-t-tied = هذه الخطة غير مرتبطة بأي خطوة. أضف خطوات إلى السياق وأعد إعدادها.
hchat-plan-in-do-list = الخطة في قائمة الأعمال.
hchat-plan-in-do-list-2 = الخطة في قائمة الأعمال؛ احتُفظ بطلبات التغيير التي كتبتها: { $join }
hchat-chosen-can-t-be = { $status }. لا يمكن استخدام النموذج المختار { $model } الآن؛ اختر نموذجًا آخر
hchat-claude-s-official-list = تضم قائمة Claude الرسمية { $usable_count ->
    [zero] { $usable_count } نماذج
    [one] نموذجًا واحدًا
    [two] نموذجين
    [few] { $usable_count } نماذج
    [many] { $usable_count } نموذجًا
   *[other] { $usable_count } نموذج
} للاختيار
hchat-these-can-t-confirm = . لا تستطيع هذه النماذج تأكيد أي نموذج أجاب فعلًا، لذا لا تُعرض بعد: { $join }
hchat-returned = أعاد { $provider } { $live_count ->
    [zero] { $live_count } نماذج
    [one] نموذجًا واحدًا
    [two] نموذجين
    [few] { $live_count } نماذج
    [many] { $live_count } نموذجًا
   *[other] { $live_count } نموذج
}
hchat-read = قُرئ · { $display } · { $bytes }
hchat-read-2 = قُرئ · { $display }

## Service views
view-workspace-clean = مساحة العمل نظيفة
view-text = { $dirty ->
    [zero] { $dirty } تغييرات غير مودَعة
    [one] تغيير واحد غير مودَع
    [two] تغييران غير مودَعين
    [few] { $dirty } تغييرات غير مودَعة
    [many] { $dirty } تغييرًا غير مودَع
   *[other] { $dirty } تغيير غير مودَع
}
view-nothing-committed-yet = لم يُودَع شيء بعد
view-not-on-branch = ليس على فرع { $hint }
view-not-in-git = ليس في Git
view-can-t-check-workspace = تعذّر فحص مساحة العمل
view-checking-workspace = جارٍ فحص مساحة العمل…
view-text-2 = { $text } ({ $detail })
view-text-3 = { $a }، { $b }
view-more = { $a }، { $b } و{ $titles_count } أخرى
view-task = هذه المهمة
view-text-4 = «{ $title }»
view-can-be-checked-once = يمكن فحصها بعد اجتياز كل المراحل المراجعة
view-interrupted = مُقاطَع
view-expired = غير محدّث
view-not-run-yet = لم يُشغَّل بعد
view-no-command-set-yet = لم يُحدَّد أمر بعد
view-stopped-as-asked-didn = أُوقف كما طلبت، ولم يكتمل
view-over-time-limit-stopped = تجاوز الحد الزمني، فأُوقف
view-round-command-or-files = تغيّرت الجولة أو الأمر أو الملفات بعد التشغيل؛ شغّله مرة أخرى
view-merged-check-found-problem = دُمج؛ وجد الفحص مشكلة
view-external-map-applied-code = طُبّقت الخريطة الخارجية؛ لم يتغيّر فرع الكود
view-merge-refused = رُفض الدمج
view-task-committed-not-merged = أُودعت المهمة؛ لم تُدمج في الفرع الهدف بعد
view-workspace-integrity = سلامة مساحة العمل
view-role-scope = الدور / النطاق
view-read-only-review = مراجعة للقراءة فقط
view-code-locations = مواضع الكود
view-business-review = مراجعة العمل
view-not-verified = لم يُتحقَّق منه
view-not-applicable = لا ينطبق
view-took = استغرق { $took }

## Activity work
aw-task-folder-missing = مجلد المهمة مفقود
aw-task-doesn-t-belong = المهمة لا تنتمي إلى worktree هذا المشروع.
aw-map-has-no-file = ليس للخريطة اسم ملف
aw-task-map-isn-t = خريطة المهمة ليست في المجلد الخاص بهذا المشروع.
aw-task-s-git-worktree = تغيّر worktree الخاص بـ Git أو فرع المهمة.
aw-changed-files = الملفات المتغيّرة
aw-places-reached = المواضع التي وصل إليها
aw-functions-not-confirmed = دوال غير مؤكَّدة
aw-place-not-on-map = موضع ليس على الخريطة
aw-code-location-needs-checking = موضع الكود يحتاج إلى فحص
aw-task-has-passed-review = اجتازت المهمة المراجعة؛ هذه الصفحة للقراءة فقط.
aw-original-task-has-passed = اجتازت المهمة الأصلية المراجعة أو دُمجت؛ هذه الصفحة للقراءة فقط.
aw-map-or-task-changed = تغيّرت الخريطة أو المهمة أثناء قراءتها؛ افحص مرة أخرى.
aw-map-changed-after-was = تغيّرت الخريطة بعد عرضها؛ افحص مرة أخرى.
aw-question-doesn-t-match = السؤال لا يطابق هذا الفحص
aw-answer-was-written-into = كُتبت الإجابة في سجل الخريطة المعروض.
aw-proposal-doesn-t-match = الاقتراح لا يطابق هذا الفحص
aw-proposal-approved-its-differences = تمت الموافقة على الاقتراح وسُجّلت فروقه.
aw-proposal-rejected = رُفض الاقتراح.
aw-changed-functions-can-only = لا يمكن وضع الدوال المتغيّرة إلا داخل worktree مهمة
aw-function-no-longer-waiting = لم تعد هذه الدالة بانتظار الوضع؛ افحص مرة أخرى.
aw-task-s-content-changed = تغيّر محتوى المهمة؛ افحص مرة أخرى.
aw-placed-in-task-map = وُضع { $code } في خريطة المهمة
aw-refresh-isn-t-write = التحديث ليس كتابة
aw-older-task-s-content = تغيّر محتوى المهمة الأقدم أو حالتها؛ افحص مرة أخرى.
aw-check-current-content-first = افحص المحتوى الحالي أولًا
aw-checking-please-wait = جارٍ الفحص؛ يُرجى الانتظار.
aw-window-has-closed = أُغلقت هذه النافذة.
aw-approved-proposal-can-t = تعذّر العثور على ذلك الاقتراح الموافَق عليه؛ افحص مرة أخرى.
aw-checking-thread-has-ended = انتهى خيط الفحص
aw-checking-current-state-failed = { $note } فشل فحص الحالة الراهنة: { $e }
aw-map-change = تغيير الخريطة

## Task actions
ha-implementing = جارٍ التنفيذ
ha-independent-review-running = مراجعة مستقلة جارية
ha-submitting-your-review = جارٍ إرسال مراجعتك
ha-checking-review-results = جارٍ فحص نتائج المراجعة
ha-starting-new-round = جارٍ بدء جولة جديدة
ha-preparing-merge-review = جارٍ تحضير مراجعة الدمج
ha-merging = جارٍ الدمج
ha-preparing-revert-review = جارٍ تحضير مراجعة التراجع
ha-reverting-merge = جارٍ التراجع عن الدمج
ha-reading-test-results = جارٍ قراءة نتائج الاختبارات
ha-saving-test-command = جارٍ حفظ أمر الاختبار
ha-running-required-tests = جارٍ تشغيل الاختبارات المطلوبة
ha-handing-over-next-phase = جارٍ تسليم المهمة إلى المرحلة التالية
ha-exporting-summary = جارٍ تصدير الملخص
ha-updating-external-tracker = جارٍ تحديث المتتبع الخارجي
ha-wait-for-current-action = انتظر حتى ينتهي الإجراء الحالي
ha-task-has-nothing-running = لا شيء قيد التشغيل في هذه المهمة.
ha-task-doing-another-step = هذه المهمة تنفّذ خطوة أخرى؛ حاول مرة أخرى بعد انتهائها.
ha-reference-material-over-64 = المادة المرجعية تتجاوز 64 كيلوبايت
ha-external-reference-json-isn = ملف JSON المرجعي الخارجي غير صالح: { $e }
ha-test = { $name }: اختبار { $known }
ha-stopped-as-asked = أُوقف { $name } كما طلبت · { $e }
ha-step-was-interrupted-unexpectedly = انقطعت هذه الخطوة على نحو غير متوقع؛ يُرجى المحاولة مرة أخرى.
ha-copied-s-summary-references = نُسخ ملخص { $name } ومراجعه
ha-added = { $name }: { $count ->
    [zero] أُضيفت { $count } مراجع للمتتبع الخارجي
    [one] أُضيف مرجع واحد للمتتبع الخارجي
    [two] أُضيف مرجعان للمتتبع الخارجي
    [few] أُضيفت { $count } مراجع للمتتبع الخارجي
    [many] أُضيف { $count } مرجعًا للمتتبع الخارجي
   *[other] أُضيف { $count } مرجع للمتتبع الخارجي
}
ha-updated = حُدّث { $name }
ha-reverted-s-merge = تم التراجع عن دمج { $name }
ha-committed-but-not-merged = أُودع { $name } لكنه لم يُدمج في الفرع الهدف بعد · { $reason }
ha-s-external-map-updated = حُدّثت الخريطة الخارجية لـ { $name }؛ { $if }. الأصل محفوظ نسخةً احتياطية في مجلد المهمة
ha-code-merged-into-target = الكود مدموج في الفرع الهدف
ha-target-branch-didn-t = لم يتغيّر الفرع الهدف
ha-merged-into-target-branch = دُمج { $name } في الفرع الهدف
ha-merged-into-target-branch-2 = دُمج { $name } في الفرع الهدف · { $reason }

## Task view
tv-task-s-worktree-moved = نُقل worktree المهمة؛ حدّث المهام قبل فتحه.
tv-worktree-can-t-be = لا يمكن فتح هذا الـ worktree في VS Code.
tv-worktree-path-can-t = { $id }: تعذّر التحقق من مسار الـ worktree
tv-git-baseline-isn-t = { $id }: خط أساس Git غير صالح
tv-external-map-applied = طُبّقت الخريطة الخارجية
tv-review-passed = اجتازت المراجعة
tv-delivered-waiting-for-review = سُلّمت، بانتظار المراجعة
tv-run-didn-t-finish = لم يكتمل أحد التشغيلات؛ يحتاج إلى فحص
tv-assigned = أُسندت
tv-committed-waiting-merge = أُودعت، بانتظار الدمج
tv-review-confirmed-waiting-merge = تأكدت المراجعة، بانتظار الدمج
tv-waiting-for-review-be = بانتظار تأكيد المراجعة
tv-waiting-run = بانتظار التشغيل
tv-some-phases-delivered = سُلّمت بعض المراحل
tv-red-line-checking-thread = انتهى خيط فحص الخطوط الحمراء
tv-phase-has-no-delivery = لا تسليم لهذه المرحلة
tv-past-delivery-has-no = لا يحتوي هذا التسليم السابق على سجل لتغييرات المرحلة
tv-changes-when-phase-delivered =
    التغييرات عند تسليم هذه المرحلة
    { $body }
tv-every-change-since-dispatch =
    كل التغييرات منذ الإسناد
    { $from_utf8_lossy }
tv-candidate-changes-external-map =
    {""}
    التغييرات المرشّحة للخريطة الخارجية
    {""}
tv-worktree-changed-while-reading = تغيّر الـ worktree أثناء القراءة؛ انظر إلى التغييرات مرة أخرى.

## Task actions
ha-code-merged = الكود مدموج في الفرع الهدف
ha-target-unchanged = لم يتغيّر الفرع الهدف

## Chat (service)

## Assembly (service)
asm-new-project-s-map = تعذّرت قراءة خريطة المشروع الجديد: { $e }
asm-new-project-s-map-2 = خريطة المشروع الجديد ليست بالتنسيق الصحيح: { $e }
asm-map-has-be-in = يجب أن تكون الخريطة داخل مجلد
asm-new-project-s-folder = تعذّر إنشاء مجلد المشروع الجديد: { $e }
asm-folder-already-has-map = هذا المجلد فيه خريطة بالفعل. لإضافة وحدات إليه، افتحه فحسب.
asm-new-project = مشروع جديد
asm-new-project-put-together = مشروع جديد مُجمَّع من وحدات موجودة. كل خطوة تذكر المستودع الذي جاءت منه وكيف تُستخدم؛ وحين يدخل كودها تكون قد استقرّت.
asm-has-no-map-yet = ليس لـ { $source } خريطة بعد. افتحه وارسم خريطة أولًا.
asm-s-map-has-no = خريطة { $source } لا تحتوي على { $step }
asm-there-s-no-assembly = لا يوجد تغيير تجميع للتراجع عنه أو إعادته.
asm-map-couldn-t-be = تعذّرت إعادة كتابة الخريطة: { $e }
asm-step-other-steps-in = هذه الخطوة مكتوبة بـ { $iter }، وباقي خطوات المشروع الجديد مكتوبة بـ { $iter2 }: لغتان مختلفتان. اختر «للمرجع فقط»، أو اربطها عبر واجهة.
asm-new-project-s-map-3 = خريطة المشروع الجديد ليست في مجلد docs.
asm-repository-has-no-map = ليس لهذا المستودع خريطة بعد.
asm-code-reading-thread-ended = انتهى خيط قراءة الكود على نحو غير متوقع
asm-assembly-order-thread-ended = انتهى خيط ترتيب التجميع على نحو غير متوقع
asm-new-project-s-map-4 = لا توجد بعد في خريطة المشروع الجديد خطوات مضافة من مستودعات أخرى.
asm-source-isn-t-in = المصدر { $name } ليس في مجموعة المستودعات؛ أعد إضافته أولًا.
asm-has-no-map = ليس لـ { $name } خريطة

## Project maps
pmaps-interface-modules-couldn-t = تعذّرت قراءة وحدات الواجهة من إعدادات المشروع؛ سيضيفها الوكيل عند رسم الخريطة
pmaps-choose-repository-folder = اختر مجلد مستودع
pmaps-repository-folder-has-no = مجلد المستودع بلا اسم
pmaps-repository-already-has-map = لهذا المستودع خريطة بالفعل؛ افتحها مباشرة
pmaps-can-t-check-whether = تعذّر التحقق مما إذا كان للمستودع خريطة بالفعل
pmaps-can-t-find-archmap = تعذّر العثور على مجلد بيانات Coevon
pmaps-can-t-read-repository = تعذّرت قراءة اسم مجلد المستودع
pmaps-there-s-already-file = يوجد ملف هناك بالفعل؛ اختر مكانًا آخر
pmaps-map-in-repository = هذه الخريطة داخل المستودع. إعداد المسودة من الكود متاح فقط للخرائط المحفوظة في مجلد التطبيق الخاص؛ ولا يُكتب شيء في المستودع.
pmaps-map-has-steps-now = في هذه الخريطة خطوات الآن، لذا لم يُكتب فوقها.
pmaps-choose-where-map-file = اختر مكان ملف الخريطة
pmaps-can-t-find-map = تعذّر العثور على مجلد الخريطة
pmaps-choose-place-in-archmap = اختر مكانًا في مجلد بيانات Coevon، خارج المستودع
pmaps-can-t-find-project = تعذّر العثور على تفضيلات المشروع
pmaps-place-keeps-project-preferences = هذا المكان يحفظ تفضيلات المشروع؛ اختر مكانًا آخر
pmaps-can-t-make-map = تعذّر إنشاء مجلد الخريطة
pmaps-can-t-make-map-2 = تعذّر إنشاء مسودة الخريطة
pmaps-can-t-write-map = تعذّرت كتابة مسودة الخريطة
pmaps-can-t-save-map = تعذّر حفظ مسودة الخريطة

## Repo group (service)
rgroup-repository-set-map-only = هذا المستودع مضبوط على «الخريطة فقط»: لا يُقرأ كوده، لذا لا يمكن رؤيته هنا. ألغِ تحديد «الخريطة فقط» في مجموعة المستودعات.
rgroup-system-stale = تغيّرت المجموعة أو إحدى الخرائط أثناء إنشاء خريطة النظام. أعد إنشاءها.
rgroup-empty-member = يجب أن يكون لكل مستودع في المجموعة اسم.
rgroup-changed = تغيّرت مجموعة المستودعات في مكان آخر. أعِد فتح النافذة وحاول مجددًا.
rgroup-already-here = هذا المستودع موجود هنا بالفعل أو مشغول.
rgroup-repo-group-couldn-t = تعذّر حفظ مجموعة المستودعات: { $e }
rgroup-repo-group-file-couldn = تعذّر حفظ ملف مجموعة المستودعات: { $e }
rgroup-repo-group-file-can = تعذّرت قراءة ملف مجموعة المستودعات هذا: { $e }
rgroup-repository-isn-t-in = ذلك المستودع ليس في مجموعة المستودعات
rgroup-repository-has-no-git = لا يوجد عنوان Git مسجّل لهذا المستودع؛ ابحث عنه بنفسك وأضف المجلد.
rgroup-folder-already-has-folder = في ذلك المكان مجلد بالاسم نفسه؛ اختر مكانًا آخر.
rgroup-doesn-t-look-like = لا يبدو هذا عنوان Git.
rgroup-choose-two-four-steps = اختر من خطوتين إلى أربع خطوات للمقارنة.
rgroup-repository-isn-t-in-2 = ذلك المستودع ليس في مجموعة المستودعات.
rgroup-isn-t-on-computer = { $name } ليس على هذا الحاسوب؛ استنسخه أولًا.
rgroup-has-no-map-yet = ليس لـ { $name } خريطة بعد.
rgroup-s-map-can-t = تعذّرت قراءة خريطة { $name }.
rgroup-system-map-needs-at = تحتاج خريطة النظام إلى مستودعين على الأقل لكل منهما خريطة. أضف مستودعات إلى المجموعة أولًا؛ وافتح ما ليس له خريطة وارسمها.
rgroup-system-map-thread-ended = انتهى خيط خريطة النظام على نحو غير متوقع
rgroup-s-map-can-t-2 = تعذّرت قراءة خريطة { $name }: { $e }
rgroup-s-map-isn-t = خريطة { $name } ليست بالتنسيق الصحيح: { $e }
rgroup-system-map-couldn-t = تعذّر حفظ خريطة النظام: { $e }

## Usage
usage-min-s = { $minutes } د { $seconds } ث
usage-s = { $seconds } ث
usage-took = استغرق { $time }
usage-text = { $actions ->
    [zero] { $actions } إجراءات
    [one] إجراء واحد
    [two] إجراءان
    [few] { $actions } إجراءات
    [many] { $actions } إجراءً
   *[other] { $actions } إجراء
}
usage-text-2 = { $calls ->
    [zero] { $calls } استدعاءات
    [one] استدعاء واحد
    [two] استدعاءان
    [few] { $calls } استدعاءات
    [many] { $calls } استدعاءً
   *[other] { $calls } استدعاء
}
usage-tokens-in-from-cache = رموز الإدخال: { $token_count } (من الذاكرة المؤقتة: { $token_count2 })
usage-tokens-in = رموز الإدخال: { $token_count }
usage-tokens-from-cache = رموز من الذاكرة المؤقتة: { $token_count }
usage-tokens-out = رموز الإخراج: { $token_count }
usage-min = { $minutes } د
usage-h = { $hours } س
usage-h-min = { $hours } س { $minutes } د
usage-about-tokens = نحو { $about } من الرموز

## Source links
srcl-source-file-can-t = تعذّر العثور على الملف المصدر { $file }
srcl-line-number-too-large = رقم السطر كبير جدًّا
srcl-line-number-outside-current = رقم السطر خارج الملف الحالي.
srcl-setting-defined-in-several = الإعداد معرَّف في عدة أماكن، لذا يتعذّر تحديد سطره المصدر.
srcl-setting-can-t-be = تعذّر العثور على الإعداد في الملف الحالي.
srcl-file-outside-worktree = الملف خارج الـ worktree
srcl-symbol-matches-in-current = يطابق الرمز { $symbol } { $rows_count ->
    [zero] { $rows_count } مواضع
    [one] موضعًا واحدًا
    [two] موضعين
    [few] { $rows_count } مواضع
    [many] { $rows_count } موضعًا
   *[other] { $rows_count } موضع
} في الملف الحالي.
srcl-function-s-place-in = تعذّر العثور على موضع هذه الدالة في الكود.
srcl-code-changed-while-finding = تغيّر الكود أثناء البحث؛ يُرجى المحاولة مرة أخرى.
srcl-vs-code-can-t = تعذّر العثور على VS Code. ثبّت VS Code وحاول مرة أخرى.
srcl-finding-current-source = جارٍ البحث عن المصدر الحالي…
srcl-source-finding-thread-has = أُغلق خيط البحث عن المصدر
srcl-source-file-has-been = حُذف الملف المصدر
srcl-copied = نُسخ { $location }
srcl-opened = فُتح { $location }

## Pre checks
hchecks-agent = هذا الوكيل
hchecks-can-t-change-code = لا يستطيع { $name } تغيير الكود على هذا الحاسوب بعد: لم يُتحقَّق من عزل ملفاته، لذا سيوقفه الفحص. استخدم Codex للتنفيذ.
hchecks-claude-code-looks-only = لا ينظر Claude Code إلا إلى مذكرة التسليم والتغييرات ونتائج الاختبارات المرسلة إليه، ولا يفتح مجلد الكود. يجب أن يكون هذا الحاسوب مسجّل الدخول إلى Claude ويشغّل وكيل أمان Claude (Claude Proxy Guard).
hchecks-claude-code-looks-only-unix = لا ينظر Claude Code إلا إلى مذكرة التسليم والتغييرات ونتائج الاختبارات المرسلة إليه، ولا يفتح مجلد الكود. يجب أن يكون هذا الحاسوب مسجّل الدخول إلى Claude.
hchecks-gemini-looks-only-at = لا ينظر Gemini إلا إلى مذكرة التسليم والتغييرات ونتائج الاختبارات المرسلة إليه؛ لا يستطيع استخدام أي أداة ولا يفتح مجلد الكود.
hchecks-checking-permissions-on-computer = جارٍ فحص الأذونات على هذا الحاسوب.
hchecks-check-permissions-on-computer = افحص الأذونات على هذا الحاسوب أولًا.
hchecks-treview-by-person = { $role }	مراجعة · بيد شخص
hchecks-t-no-agent-set = { $role }	{ $part } · لم يُحدَّد وكيل
hchecks-tsees-only-what-s = { $role }	يرى ما يُرسل إليه فقط · { $actual } · لا يُرسل إلا مذكرة التسليم والخطوات المختارة وتغييرات هذا الدور ونتائج الاختبارات المطلوبة؛ ولا يستطيع استخدام الأدوات
hchecks-tthis-kind-review-can = { $role }	لا يمكن استخدام هذا النوع من المراجعة الآن: { $e }
hchecks-version-unknown = الإصدار غير معروف
hchecks-t-usable-t = { $role }	{ $part } · { $name } { $model } · قابل للاستخدام	{ $version } · { $detail }
hchecks-t-blocked-t = { $role }	{ $part } · { $name } { $model } · محظور: { $detail }	{ $version }
hchecks-preview-thread-was-interrupted = انقطع خيط المعاينة
hchecks-pre-check-thread-has = أُغلق خيط الفحص المسبق.

## Session
hsession-older-project-preferences-couldn = تعذّرت قراءة تفضيلات المشروع القديمة: { $e }
hsession-project-preferences-couldn-t = تعذّرت قراءة تفضيلات المشروع: { $e }
hsession-map-activity-waiting-for = تعذّرت قراءة نشاط الخريطة الذي ينتظر المراجعة: { $e }
hsession-recent-projects-couldn-t = تعذّر حفظ المشاريع الأخيرة: { $e }
window-state-unsaved = توجد تغييرات غير محفوظة على هذه الخريطة
window-state-conflict = عدّلت نافذة أخرى الطلب نفسه أو أمر الاختبار نفسه. بقيت النسخة المحفوظة سليمة. اختر الإلغاء لنسخ تعديلاتك أولًا.
window-state-unavailable = تعذّر حفظ إعدادات النافذة لهذه الخريطة. تحقّق من صلاحيات الوصول إلى الملف أو اختر الإلغاء لنسخ تعديلاتك أولًا.
window-state-discard = تجاهل التغييرات غير المحفوظة
hsession-orders-changed = تغيّرت المهام المحددة. راجع القائمة المحدّثة قبل المتابعة.
hsession-uncertain-target = تغيّر موضع الشيفرة الأصلي لـ { $id }. احتفظ بملاحظاتك، ثم أزل المرجع القديم وأعد اختيار الهدف.
hsession-preferences-conflict = غيّرت نافذة أخرى البيانات نفسها. انسخ التعديلات التي تريد الاحتفاظ بها. للتخلي عن التعديلات غير المحفوظة، أعد فتح الخريطة الحالية.
hsession-project-preferences-couldn-t-2 = تعذّر حفظ تفضيلات المشروع: { $e }
hsession-task-can-t-be = تعذّر العثور على هذه المهمة؛ حدّث قائمة المهام.
hsession-project-s-tasks-couldn = تعذّرت قراءة مهام المشروع؛ حدّث وحاول مرة أخرى
hsession-current-map-couldn-t = تعذّرت قراءة الخريطة الحالية
hsession-map-has-changed-open = تغيّرت الخريطة؛ افتحها مرة أخرى قبل إصلاحها
hsession-map-do-item-couldn = تعذّر حفظ عنصر قائمة الأعمال الخاص بالخريطة؛ يُرجى المحاولة مرة أخرى
hsession-what-you-selected-no = ما حدّدته لم يعد على الخريطة؛ حدّد مرة أخرى.
hsession-frozen-waiting-for-you = { $task_name } مجمّدة وتنتظر أن تبدأها.

## Workspace agents
hagents-what-agent-said-about = ما قاله الوكيل عن نفسه، دون تحقق
hagents-submitted-map-proposal = قدّم اقتراحًا للخريطة
hagents-reported-interface-evidence = أبلغ عن أدلة الواجهات
hagents-reported-test-results = أبلغ عن نتائج الاختبارات
hagents-earlier-record-not-checked = سجل سابق، لم يُفحص الآن
hagents-round = الجولة { $round }

## Service: task_info
task-info-task-root-folder-can = تعذّر العثور على المجلد الجذر للمهام
task-info-older-task-isn-t = المهمة الأقدم ليست في المشروع الحالي
task-info-task-reading-thread-has = انتهى خيط قراءة المهام.
task-info-frozen-prompt-settings = { $stage_name } · الموجّه والإعدادات المجمّدة
task-info-task-s-round-has = تغيّرت جولة المهمة؛ افتحها مرة أخرى.
task-info-phase-can-t-be = تعذّر العثور على هذه المرحلة؛ حدّث المهام.

## Service: dispatch/review
dispatch-review-file-isn-t-among = هذا الملف ليس من الملفات التي يمكن اختيارها.
dispatch-review-several-phases-picked-map = اختارت عدة مراحل هذه الخريطة؛ أزلها من المراحل الأخرى، أو أسندها كلًّا على حدة
dispatch-review-project-has-uncommitted-changes = في المشروع تغييرات غير مودَعة. أودِعها أو تراجع عنها أولًا، ثم أسند.
dispatch-review-choose-agent-implements = { $role }: اختر الوكيل المنفّذ.
dispatch-review-choose-how-s-reviewed = { $role }: اختر طريقة المراجعة.
dispatch-review-enter-review-model-or = { $role }: أدخل نموذج المراجعة، أو غيّرها إلى المراجعة اليدوية.
dispatch-review-review-implementation-use-same = { $role }: تستخدم المراجعة والتنفيذ النموذج نفسه، فلا تكون المراجعة مستقلة. اختر نموذج مراجعة آخر، أو راجع يدويًّا.
dispatch-review-tick-at-least-one = { $name }: حدّد ملفًا واحدًا على الأقل يُسمح له بتغييره.

## Service: next
next-round-has-already-passed = اجتازت هذه الجولة المراجعة بالفعل
next-phase-has-already-delivered = سلّمت هذه المرحلة بالفعل
next-run-didn-t-end = لم ينتهِ أحد التشغيلات على نحو طبيعي؛ اختر «فحص التشغيلات غير المكتملة» أولًا
next-task-has-stopped-start = توقفت المهمة؛ ابدأ جولة جديدة للمتابعة
next-finish-phase-depends-on = أنهِ المرحلة التي تعتمد عليها أولًا
next-can-be-reviewed-once = يمكن مراجعتها بعد أن تسلّم كل المراحل

## Service: map_updates
map-updates-map-update-agent-handed = تحديث الخريطة الذي سلّمه الوكيل فيه ما لا يستطيع التطبيق قراءته. اطلب من الوكيل تشغيل الفحص والإصلاح حتى ينجح، ثم تسليمه.
map-updates-changed = تغيّرت الخريطة أو التحديث المقترح. راجع المحتوى مرة أخرى.
map-updates-no-map-update-waiting = لا يوجد تحديث للخريطة بانتظار المراجعة
map-updates-after-accepting-map-check = بعد القبول يفشل فحص الخريطة: { $first }
map-updates-map-update-agent-handed-2 = تحديث الخريطة الذي سلّمه الوكيل ليس JSON كاملًا؛ يوجد خطأ قرب السطر { $line }. اطلب من الوكيل إصلاحه ثم تسليمه.
map-updates-what-agent-handed-in = ما سلّمه الوكيل ليس خريطة: لا توجد فيه قائمة أقسام. اطلب من الوكيل نسخ الخريطة كما يقول الطلب، ثم تغييرها.
map-updates-map-update-agent-handed-3 = تحديث الخريطة الذي سلّمه الوكيل لم يجتز الفحص ({ $found_count ->
    [zero] { $found_count } مواضع
    [one] موضع واحد
    [two] موضعان
    [few] { $found_count } مواضع
    [many] { $found_count } موضعًا
   *[other] { $found_count } موضع
})، مثلًا: { $first }. اطلب من الوكيل تشغيل الفحص والإصلاح حتى ينجح، ثم تسليمه.

## Service: dispatch/scope
dispatch-scope-file-scope-must-be = يجب أن يتكون نطاق الملفات من ملفات نسبية إلى المستودع، دون مسارات أصل.
dispatch-scope-parent-folder-missing = المجلد الأصل مفقود
dispatch-scope-new-file-s-parent = يجب أن يكون المجلد الأصل للملف الجديد موجودًا وقابلًا للتحقق
dispatch-scope-new-file-s-parent-2 = المجلد الأصل للملف الجديد خارج المستودع.
dispatch-scope-work-can-t-be = لا يمكن إسناد العمل إلى هذا المجلد.
dispatch-scope-file-name-missing = اسم الملف مفقود
dispatch-scope-code-scope-has-absolute = في نطاق الكود مسار مطلق أو مسار أصل.
dispatch-scope-code-location-outside-repository = موضع الكود خارج المستودع
dispatch-scope-code-location-can-t = لا يمكن إسناد موضع الكود { $name }

## Service: dispatch/freeze
dispatch-freeze-scope-map-covers-has = تغيّر النطاق الذي تغطيه الخريطة؛ راجع مرة أخرى.
dispatch-freeze-roles-have-changed-review = تغيّرت الأدوار؛ راجع مرة أخرى.
dispatch-freeze-some-files-weren-t = لم تُعرض عليك بعض الملفات في ورقة المراجعة؛ راجع مرة أخرى.
dispatch-freeze-required-tests-set-by = لا يمكن إزالة الاختبارات المطلوبة التي حددتها الخريطة. لتغييرها، غيّر الخريطة أولًا.
dispatch-freeze-do-items-roles-branch = تغيّرت عناصر قائمة الأعمال أو الأدوار أو الفرع أو الخريطة؛ راجع مرة أخرى.
dispatch-freeze-review-sheet-doesn-t = ورقة المراجعة لا تطابق الوضع الحالي؛ راجع مرة أخرى قبل الإسناد.
dispatch-freeze-worktree-kept-at = { $e }. الـ worktree محفوظ في { $folder }

## Service: decisions
decisions-phase = هذه المرحلة
decisions-question-waiting-for-your = سؤال بانتظار إجابتك
decisions-agent-asked-question-needs = طرح وكيل سؤالًا ويحتاج إلى مزيد من المعلومات منك.
decisions-map-differences-waiting-for = فروق الخريطة بانتظار المراجعة
decisions-check-proposal-s-changes = افحص تغييرات الاقتراح، ثم قرّر ما إذا كنت توافق عليه.
decisions-version-plan-has-work = في الإصدار { $version } من الخطة عناصر عمل في قائمة الأعمال، تنتظر مراجعتك وإسنادها
decisions-version-plan-isn-t = الإصدار { $version } من الخطة ليس في قائمة الأعمال بعد

## Service: drill/layers
drill-layers-step-no-longer-on = لم تعد تلك الخطوة على الخريطة. عُد إلى الخريطة وانظر.
drill-layers-stage-no-longer-on = لم يعد ذلك القسم على الخريطة. عُد إلى الخريطة وانظر.
drill-layers-interface-no-longer-on = لم تعد تلك الواجهة على الخريطة. عُد إلى الخريطة وانظر.
drill-layers-not-on-map = ليس على الخريطة
drill-layers-function-can-t-be = لم يعد العثور على هذه الدالة في الكود ممكنًا؛ ربما أُعيدت تسميتها أو نُقلت. اصعد مستوى واحدًا وانظر.
drill-layers-level-isn-t-recognized = هذا المستوى غير معروف. عُد إلى الخريطة وحاول مرة أخرى.

## Service: code_facts
code-facts-code-reading-component-installed = تعذّر العثور على مكوّن قراءة الكود المثبّت مع Coevon. أعد التثبيت، ثم حاول مرة أخرى.
code-facts-project-s-code-folder = تعذّرت قراءة مجلد كود المشروع. تحقق من صلاحيات الوصول إلى المجلد المحدد ومستودع Git الخاص به.
code-facts-code-folder-has-index = في مجلد الكود فهرس تركته أداة أخرى؛ احذفه، ثم حاول مرة أخرى.
code-facts-reading-code-was-cancelled = أُلغيت قراءة الكود.
code-facts-reading-code-timed-out = انتهت مهلة قراءة الكود. يحدث هذا مع المشاريع الكبيرة جدًّا؛ حاول لاحقًا.
code-facts-code-couldn-t-be = تعذّرت قراءة الكود كاملًا؛ حاول لاحقًا.

## Service: chat/proposals
chat-proposals-version-plan-doesn-t = هذا الإصدار من الخطة غير موجود
chat-proposals-there-s-newer-version = يوجد إصدار أحدث من الخطة؛ راجعه مرة أخرى.
chat-proposals-business-plan-missing = خطة العمل مفقودة
chat-proposals-add-steps-context-make = أضف خطوات إلى السياق وأعدّ خطة تقنية جديدة، ثم راجعها وأسندها.
chat-proposals-question-doesn-t-lead = السؤال لا يؤدي إلى إسناد.

## Service: map_watch
map-watch-outside-change-can-t = تعذّرت قراءة التغيير الخارجي مرة أخرى، لذا تبقى الخريطة المقروءة آخر مرة معروضة. { $e }
map-watch-outside-change-switched-map = بدّل تغيير خارجي مساحة عمل الخريطة؛ افتح المشروع مرة أخرى للتأكيد.
map-watch-loaded-map-changed-outside = حُمّلت الخريطة التي تغيّرت من الخارج.
map-watch-map-activity-waiting-for = {" "}تعذّر تحديث نشاط الخريطة الذي ينتظر المراجعة في الوقت الحالي.

## Service: project/legacy
project-legacy-older-map-difference = فرق سابق في الخريطة { $d }
project-legacy-older-do-item = عنصر سابق في قائمة الأعمال

## Service: extensions
extensions-no-such-extension = لا توجد إضافة كهذه
extensions-extension-settings-couldn-t = تعذّر حفظ إعدادات الإضافة: { $e }

## Service: task_view/compare
task-view-compare-step-comparison-was-interrupted = انقطعت مقارنة الخطوات.
task-view-compare-steps-actually-changed-can = يتعذّر الآن فحص الخطوات التي تغيّرت فعلًا؛ حدّث المهمة وحاول مرة أخرى.

## Service: roles
roles-project-has-no-role = ليس في المشروع دور { $id }.
roles-roles-were-updated-from = حُدّثت الأدوار من نافذة أخرى؛ ألغِ وافتحها مرة أخرى.

## Service: dispatch/roles
dispatch-roles-no-team-roles = لا توجد أدوار للفريق
dispatch-roles-role-has-no-id = دور بلا معرّف

## Service: repo_status
repo-status-git-status-thread-has = انتهى خيط حالة Git

## Service: main
main-unrecognized-request = طلب غير معروف: { $e }

## Service: creating
creating-code-reading-thread-ended = انتهى خيط قراءة الكود على نحو غير متوقع.

## Service: first_map
first-map-summary = مسودة مستخلصة من الكود: { $stages ->
    [zero] { $stages } أقسام
    [one] قسم واحد ({ $stages })
    [two] قسمان ({ $stages })
    [few] { $stages } أقسام
    [many] { $stages } قسمًا
   *[other] { $stages } قسم
}، { $steps ->
    [zero] { $steps } خطوات
    [one] خطوة واحدة ({ $steps })
    [two] خطوتان ({ $steps })
    [few] { $steps } خطوات
    [many] { $steps } خطوةً
   *[other] { $steps } خطوة
}. لم يراجعها أحد بعد.
first-map-summary-reviewed = خريطة مستخلصة من الكود: { $stages ->
    [zero] { $stages } أقسام
    [one] قسم واحد ({ $stages })
    [two] قسمان ({ $stages })
    [few] { $stages } أقسام
    [many] { $stages } قسمًا
   *[other] { $stages } قسم
}، { $steps ->
    [zero] { $steps } خطوات
    [one] خطوة واحدة ({ $steps })
    [two] خطوتان ({ $steps })
    [few] { $steps } خطوات
    [many] { $steps } خطوةً
   *[other] { $steps } خطوة
}. اكتملت المراجعة.
first-map-version = مسودة
first-map-stage-and-more = { $name } وغيرها
first-map-title-in = { $title } ({ $place })
first-map-list-sep = ،{" "}
first-map-lane-main = البرنامج الرئيسي
first-map-lane-isr = المقاطعات
first-map-lane-task = المهام وخيوط التنفيذ
first-map-lane-timer = المؤقتات
first-map-lane-frame = حلقة الإطارات
first-map-lane-host = نقاط توسعة المضيف
first-map-context-entry = نقطة دخول
first-map-context-isr = مقاطعة
first-map-context-callback = دالة استدعاء راجع للمقاطعة
first-map-context-task = مهمة أو خيط تنفيذ
first-map-context-timer = مؤقت
first-map-context-frame = حلقة إطارات
first-map-context-host = نقطة توسعة المضيف
first-map-more-files = { $count } ملفات منها { $file }
first-map-more-files-detail = استكشف هذه الملفات بدءًا من { $names }. لكل ملف دالة تمثله، ولا يدل ترتيبها على سلسلة استدعاءات.
first-map-step-where = في { $file }، السطر { $line }.{" "}
overview-choose-folder = اختر مجلدًا لفتح خريطته
overview-folder-only = تغطي هذه الخطوة ملفات المجلد الحالي. افتح الملف من موقعه في التعليمات البرمجية.
overview-no-index = لا تتضمن نظرة المجلدات فهرس الدوال. افتح خريطة فرعية لعرض الدوال والتغييرات.
overview-summary = تضم الشجرة { $files } من الملفات و{ $dirs } من المجلدات الفرعية. توضح الروابط قواعد Kbuild. افتح مجلدًا لاستكشافه.
overview-summary-folders = يضم المجلد { $files } من الملفات و{ $dirs } من المجلدات الفرعية. افتح مجلدًا لاستكشافه.
overview-empty-folder = لا يحتوي هذا المجلد على ملفات يمكن وضعها على خريطة.
overview-count = ملفات المجموعة · { $files }
overview-lane = شجرة المصدر
overview-root = ملفات الجذر
overview-core = الإقلاع والنواة
overview-memory = الذاكرة والمكتبات
overview-storage = أنظمة الملفات والإدخال والإخراج
overview-network = الشبكات
overview-devices = برامج التشغيل والصوت
overview-arch = المعماريات والمحاكاة الافتراضية
overview-security = الأمان والتشفير
overview-interfaces = الواجهات والأمثلة
overview-tools = أدوات التطوير
overview-docs = الوثائق والتراخيص
first-map-direct-call = استدعاء مباشر
first-map-step-callers-none = لم يُعثر على أي استدعاء لهذه الدالة
first-map-step-callers = تُستدعى هذه الدالة من { $count ->
    [zero] { $count } مواضع
    [one] موضع واحد ({ $count })
    [two] موضعين ({ $count })
    [few] { $count } مواضع
    [many] { $count } موضعًا
   *[other] { $count } موضع
}
first-map-step-callers-outside = تُستدعى هذه الدالة من { $count ->
    [zero] { $count } مواضع
    [one] موضع واحد ({ $count })
    [two] موضعين ({ $count })
    [few] { $count } مواضع
    [many] { $count } موضعًا
   *[other] { $count } موضع
}، منها { $outside ->
    [zero] { $outside } مواضع
    [one] موضع واحد ({ $outside })
    [two] موضعان ({ $outside })
    [few] { $outside } مواضع
    [many] { $outside } موضعًا
   *[other] { $outside } موضع
} في أقسام أخرى
first-map-step-calls-none = ؛ ولا تستدعي أي دالة أخرى في المشروع.{" "}
first-map-step-calls = ؛ وتستدعي { $names }.{" "}
first-map-step-calls-more = ؛ وتستدعي ما مجموعه { $count ->
    [zero] { $count } دوال
    [one] دالة واحدة ({ $count })
    [two] دالتين ({ $count })
    [few] { $count } دوال
    [many] { $count } دالةً
   *[other] { $count } دالة
}، منها { $names }.{" "}
first-map-step-scanned = صنّفها الفحص على أنها: { $kinds }.
first-map-module-found = رصد الفحص استخدام هذه الواجهة في { $count ->
    [zero] { $count } مواضع
    [one] موضع واحد ({ $count })
    [two] موضعين ({ $count })
    [few] { $count } مواضع
    [many] { $count } موضعًا
   *[other] { $count } موضع
} من الكود. لم يراجعها أحد بعد.
first-map-nothing-to-draw = لم يُعثر في الكود على دالة يمكن وضعها على الخريطة. قد لا يضم المشروع سوى اختبارات أو أمثلة أو كود بلغة غير مدعومة.
first-map-malformed = تنسيق المسودة غير صحيح: { $problem }
first-map-unchecked = لم تجتز المسودة فحص الخريطة: { $problems }
first-map-problems-sep = ؛{" "}
first-map-none-passed = لم تجتز أي دالة فحص الخريطة، لذا تعذّر إنشاء المسودة.
first-map-still-problems = ما زالت في المسودة مشكلات بعد ثلاثة فحوص.

## Service: dispatch/prepare
dispatch-prepare-steps = الخطوات
dispatch-prepare-files = الملفات
dispatch-prepare-another-task = مهمة أخرى
dispatch-prepare-task-still-holds-finish = لا تزال المهمة { $task } تشغل { $join }. أنهِها أو أوقفها أولًا، أو أزل التداخل.
dispatch-prepare-and = {" "}و{" "}
dispatch-prepare-map-has-changed-open = تغيّرت الخريطة؛ افتحها مرة أخرى قبل المراجعة.
dispatch-prepare-choose-at-least-one = اختر عنصرًا واحدًا على الأقل من قائمة الأعمال.
dispatch-prepare-plan-s-record-has = تغيّر سجل الخطة؛ أضفها إلى قائمة الأعمال مرة أخرى.
dispatch-prepare-original-approval-record-missing = سجل الموافقة الأصلي مفقود
dispatch-prepare-difference-has-no-approval = لا موافقة على هذا الفرق
dispatch-prepare-plan-s-history-doesn = سجل الخطة غير موجود
dispatch-prepare-refers-older-plan-review = { $step } يشير إلى خطة أقدم؛ راجع الإصدار الأحدث مرة أخرى.
dispatch-prepare-drawing-map-fixing-map = رسم الخريطة وإصلاح الخريطة يغيّران أشياء مختلفة؛ أسندهما كلًّا على حدة
dispatch-prepare-source-root-outside-worktree = جذر المصدر خارج الـ worktree
dispatch-prepare-reviewed-business-plan-missing = خطة العمل التي رُوجعت مفقودة
dispatch-prepare-roles-goal-or-map = تغيّرت الأدوار أو الهدف أو الإجراء على الخريطة؛ راجع خطة العمل مرة أخرى.
dispatch-prepare-work-item-isn-t = لا يُسمح لبند العمل هذا بتغيير الخريطة.
dispatch-prepare-can-t-be-found = تعذّر العثور على { $id } في الخريطة
dispatch-prepare-has-no-code-scope = ليس لـ { $step } نطاق كود لتجميده؛ اربط موضع كود على الخريطة أولًا.
dispatch-prepare-couldn-t-be-confirmed = تعذّر التأكد مما إذا كان هذا سيغيّر الموضع نفسه الذي تغيّره مهمة أخرى: { $join }. حاول لاحقًا.
dispatch-prepare-chosen-steps-or-files = الخطوات أو الملفات المختارة تشغلها مهمة أخرى؛ انتظر حتى تنتهي قبل الإسناد

## Round limits
limits-reached-actions = بلغت الحد الذي وضعته: { $limit ->
    [zero] { $limit } إجراءات
    [one] إجراء واحد
    [two] إجراءان
    [few] { $limit } إجراءات
    [many] { $limit } إجراءً
   *[other] { $limit } إجراء
}
limits-reached-minutes = بلغت الحد الذي وضعته: { $limit ->
    [zero] { $limit } دقائق
    [one] دقيقة واحدة
    [two] دقيقتان
    [few] { $limit } دقائق
    [many] { $limit } دقيقةً
   *[other] { $limit } دقيقة
}

## Runtime: run_host/redlines
redlines-checked-task-worktree-target = فُحص worktree المهمة والفرع الهدف والخريطة الأصلية
redlines-worktree-changed-during-read = تغيّر الـ worktree أثناء المراجعة للقراءة فقط
redlines-waiting-for-independent-review = بانتظار المراجعة المستقلة
redlines-review-snapshot-doesn-t = لقطة المراجعة لا تطابق المحتوى الحالي
redlines-worktree-snapshots-before-after = لقطتا الـ worktree قبل المراجعة وبعدها متطابقتان
redlines-waiting-for-business-verdict = بانتظار حكم العمل
redlines-business-verdict-for-earlier = حكم العمل يخص لقطة سابقة
redlines-independent-review-passed = اجتازت المراجعة المستقلة
redlines-independent-review-sent-back = أعادته المراجعة المستقلة
redlines-phase-has-no-frozen = ليس لهذه المرحلة اختبارات مطلوبة مجمّدة
redlines-checked-host-s-report = فُحص تقرير الخدمة الخلفية ورمز الخروج
redlines-required-test-ended-with = انتهى اختبار مطلوب برمز خروج غير صفري
redlines-test-report-command-round = تغيّر تقرير الاختبار أو الأمر أو الجولة أو لقطة الـ worktree
redlines-test-running = الاختبار قيد التشغيل
redlines-test-was-interrupted-without = انقطع الاختبار دون نتيجة كاملة
redlines-candidate-map-will-be = ستُفحص الخريطة المرشّحة عند المراجعة
redlines-command-saved-waiting-run = حُفظ الأمر، بانتظار التشغيل
redlines-checked-host-test-report = فُحص تقرير اختبار الخدمة الخلفية المرتبط بالمراجعة
redlines-snapshot-or-test-report = تغيّرت اللقطة أو تقرير الاختبار المرتبط بالمراجعة
redlines-existing-test-evidence-has = انتهت صلاحية أدلة الاختبار الموجودة
redlines-host-test-evidence-missing = أدلة اختبار الخدمة الخلفية مفقودة
redlines-task-s-content-changed = تغيّر محتوى المهمة أثناء الفحص؛ حدّث «المهام».
redlines-review-verdict-for-earlier = حكم المراجعة يخص لقطة سابقة
redlines-phase-didn-t-pass = لم تجتز إحدى المراحل
redlines-waiting-for-phases-review = بانتظار أحكام مراجعة المراحل
redlines-waiting-for-sign-off = بانتظار سبب اعتماد يُكتب يدويًّا
redlines-signed-off-with-reason = اعتُمد بسبب كُتب يدويًّا
redlines-item = البند { $key }: { $text }. { $detail }
redlines-checked-frozen-role-scope = فُحص نطاق الدور المجمّد و{ $changes_count ->
    [zero] { $changes_count } تغييرات صافية
    [one] تغيير صافٍ واحد
    [two] تغييران صافيان
    [few] { $changes_count } تغييرات صافية
    [many] { $changes_count } تغييرًا صافيًا
   *[other] { $changes_count } تغيير صافٍ
}
redlines-outside-frozen-scope = خارج النطاق المجمّد: { $into_iter }
redlines-problem-found-in-check = وُجدت مشكلة في الفحص بعد الدمج
redlines-checked-at-final-review = فُحص عند المراجعة النهائية والدمج
redlines-checked-at-final-review-2 = فُحص عند المراجعة النهائية

## Runtime: run_host/mod
mod-frozen-phase-missing = المرحلة المجمّدة مفقودة
mod-scope-drawing-or-fixing = تغيّر نطاق رسم الخريطة أو إصلاحها؛ راجع مرة أخرى
mod-acceptance-conditions-numbers-or = أرقام شروط القبول أو محتواها غير متطابقة؛ راجع مرة أخرى.
mod-task-root-folder-missing = المجلد الجذر للمهام مفقود
mod-task-worktree-s-record = سجل worktree المهمة لا يطابق تأكيد الإسناد
mod-task-s-round-has = تغيّرت جولة المهمة؛ افحصها قبل المتابعة.
mod-not-valid-task-folder = ليس مجلد مهمة صالحًا
mod-task-was-reverted = تم التراجع عن المهمة
mod-external-map-was-applied = طُبّقت الخريطة الخارجية وانتهت المهمة
mod-task-merged = دُمجت المهمة { $as_str }
mod-original-map-changed-after = تغيّرت الخريطة الأصلية بعد التأكيد؛ راجع مرة أخرى: { $original }
mod-phase-isn-t-in = المرحلة { $id } ليست في الخطة المجمّدة
mod-task-has-passed-review = اجتازت المهمة المراجعة؛ لا يمكن تغيير ما اجتاز المراجعة.
mod-task-worktree-changed-since = تغيّر worktree المهمة منذ عرضه؛ افحص مرة أخرى.
mod-material-review-session = جلسة المراجعة بالمواد { $session_id }
mod-round-has-already-passed = اجتازت هذه الجولة المراجعة بالفعل. راجع ما سيُدمج مرة أخرى؛ لا حاجة إلى بدء التنفيذ من جديد
mod-task-has-stopped-current = توقفت المهمة؛ الـ worktree الحالي محفوظ
mod-worktree-changed-while-recording = تغيّر الـ worktree أثناء تسجيل تغييرات المرحلة
mod-task-map-isn-t = خريطة المهمة غير صالحة: { $e }
mod-map-from-before-fix = تعذّرت قراءة الخريطة السابقة للإصلاح
mod-original-map-isn-t = الخريطة الأصلية غير صالحة
mod-candidate-map-isn-t = الخريطة المرشّحة غير صالحة
mod-not-every-approved-map = لم تُنفَّذ كل فروق الخريطة الموافَق عليها: { $json }
mod-item-content-changed-review = البند { $key }: تغيّر المحتوى؛ راجعه مرة أخرى.
mod-frozen-phase-input-missing = مدخلات المرحلة المجمّدة مفقودة
mod-content-differs-from-proof = المحتوى يختلف عن الدليل الذي راجعه المستخدم
mod-worktree-changed-during-review = تغيّر الـ worktree أثناء المراجعة
mod-review-receipt-missing = إيصال المراجعة مفقود

## Runtime: run_host/revert
revert-revert-form-changed-prepare = تغيّر نموذج التراجع؛ حضّره مرة أخرى
revert-revert-content-in-temporary = يتعذّر فحص محتوى التراجع في الـ worktree المؤقت
revert-target-branch-couldn-t = تعذّر التقديم السريع للفرع الهدف؛ افحص نسخة العمل وحضّر مرة أخرى
revert-revert-content-in-target = يحتاج محتوى التراجع في نسخة العمل الهدف إلى فحص جديد
revert-revert-commit-has-landed = وصل إيداع التراجع إلى الفرع الهدف؛ لا يزال التراجع يحتاج إلى فحص. { $reason }
revert-task-s-merge-record = تعذّرت قراءة سجل دمج المهمة
revert-task-s-commit-record = يتعذّر فحص سجل إيداعات المهمة
revert-merge-didn-t-land = لم يصل هذا الدمج إلى الفرع الهدف، فلا حاجة إلى التراجع عنه
revert-task-has-no-merge = ليس لهذه المهمة سجل دمج بعد
revert-merge-has-already-been = تم التراجع عن هذا الدمج بالفعل
revert-checkable-merge-commit-missing = إيداع دمج قابل للفحص مفقود
revert-merge-record-doesn-t = سجل الدمج لا يطابق هدف الإسناد
revert-external-map-s-merge = تعذّرت قراءة سجل تأكيد دمج الخريطة الخارجية
revert-map-check-record-applied = سجل فحص الخريطة المطبَّق آنذاك مفقود
revert-external-map-doesn-t = الخريطة الخارجية لا تطابق سجل تأكيد الدمج
revert-map-backup-from-before = النسخة الاحتياطية للخريطة من قبل الدمج مفقودة
revert-target-branch-s-current = لا يحتوي السجل الحالي للفرع الهدف على إيداع الدمج هذا
revert-earlier-revert-confirmation-can = يتعذّر فحص تأكيد التراجع السابق
revert-task-has-another-action = لهذه المهمة إجراء آخر جارٍ؛ حضّر التراجع لاحقًا
revert-landed-revert-commit-s = تعذّرت قراءة رسالة إيداع التراجع الذي وصل
revert-revert-commit-has-landed-2 = وصل إيداع التراجع إلى الفرع الهدف؛ تحتاج الملفات في نسخة العمل الهدف إلى فحص جديد
revert-task-has-another-action-2 = لهذه المهمة إجراء آخر جارٍ؛ أكّد التراجع لاحقًا
revert-revert-confirmation-couldn-t = تعذّرت كتابة تأكيد التراجع في سجل المهمة
revert-revert-has-landed-but = وصل التراجع، لكن تعذّرت كتابة النتيجة في سجل المهمة. حضّره مرة أخرى وافحصه
revert-reason-for-refusing-couldn = { $reason }. تعذّرت كتابة سبب الرفض في سجل المهمة

## Runtime: integration
integration-target-branch-or-head = تغيّر الفرع الهدف أو HEAD. المتوقع { $target } @ { $expected }، والموجود { $branch } @ { $head }
integration-target-workspace-has = في مساحة العمل الهدف { $paths_count ->
    [zero] { $paths_count } مسارات غير مودَعة
    [one] مسار واحد غير مودَع
    [two] مساران غير مودَعين
    [few] { $paths_count } مسارات غير مودَعة
    [many] { $paths_count } مسارًا غير مودَع
   *[other] { $paths_count } مسار غير مودَع
}. { $names }
integration-path-outside-scope = مسار خارج النطاق
integration-file-type-or-content = يتعذّر فحص نوع الملف أو محتواه داخل الـ worktree
integration-current-review-receipt-missing = إيصال المراجعة الحالي مفقود
integration-task-target-branch-or = المهمة أو الفرع الهدف أو جولة المراجعة غير متطابقة
integration-review-receipt-has-expired = انتهت صلاحية إيصال المراجعة
integration-external-map-has-no = ليس للخريطة الخارجية إذن مجمّد، أو تغيّر أصلها
integration-task-folder-missing = مجلد المهمة مفقود
integration-another-merge-under-way = دمج آخر جارٍ
integration-review-sheet-changed-or = تغيّرت ورقة المراجعة، أو رسالة الإيداع مفقودة
integration-task-branch-changed = تغيّر فرع المهمة
integration-review-tick-confirm-external = راجع وحدّد للتأكيد على فروق الخريطة الخارجية كلًّا على حدة
integration-there-are-no-changes = لا توجد تغييرات للدمج
integration-external-map-s-review = انتهت صلاحية مراجعة الخريطة الخارجية
integration-task-branch-has-moved = ابتعد فرع المهمة عن خط الأساس المجمّد
integration-worktree-changed-before-committing = تغيّر الـ worktree قبل الإيداع
integration-files-changed-after-staging = تغيّرت ملفات بعد التجهيز؛ راجع مرة أخرى
integration-commit-hook-changed-content = يختلف محتوى الإيداع أو سجله عمّا تمت مراجعته. راجعه مجددًا قبل الدمج.
integration-committed-but-task-worktree = أُودع، لكن worktree المهمة لا يزال فيه تغييرات
integration-git-checkout-filter-would = سيغيّر مرشّح سحب في Git المحتوى الذي رُوجع لـ { $file }؛ راجعه مرة أخرى بصيغة نسخة العمل الهدف
integration-target-workspace-s-file = يحتاج محتوى ملفات مساحة العمل الهدف إلى فحص جديد. { $path }
integration-code-merged-external-map = الكود مدموج؛ الخريطة الخارجية لم تُحدَّث بعد. { $reason }

## Runtime: run_host/revert/checkout
revert-checkout-commit-history-can-t = يتعذّر فحص سجل الإيداعات
revert-checkout-commit-history-in-repository = يتعذّر فحص سجل الإيداعات في المستودع
revert-checkout-current-checkout-isn-t = نسخة العمل الحالية ليست على الفرع الهدف لهذا الدمج
revert-checkout-target-workspace-can-t = يتعذّر فحص مساحة العمل الهدف
revert-checkout-target-workspace-has = في مساحة العمل الهدف { $dirty_count ->
    [zero] { $dirty_count } ملفات غير مودَعة
    [one] ملف واحد غير مودَع
    [two] ملفان غير مودَعين
    [few] { $dirty_count } ملفات غير مودَعة
    [many] { $dirty_count } ملفًا غير مودَع
   *[other] { $dirty_count } ملف غير مودَع
}
revert-checkout-target-branch-s-current = يتعذّر فحص الإيداع الحالي للفرع الهدف
revert-checkout-files-revert-touches-can = تعذّرت قراءة الملفات التي يمسّها التراجع
revert-checkout-file-name-can-t = يتعذّر عرض اسم ملف، لذا لا يمكن تأكيد التراجع
revert-checkout-revert-s-temporary-folder = تعذّر إنشاء المجلد المؤقت للتراجع
revert-checkout-temporary-worktree-s-path = تعذّرت قراءة مسار الـ worktree المؤقت
revert-checkout-revert-s-temporary-worktree = تعذّر إنشاء الـ worktree المؤقت للتراجع
revert-checkout-merge-commit-doesn-t = إيداع الدمج لا يطابق خط أساس الإسناد
revert-checkout-external-map-s-merge = يتعذّر فحص أساس دمج الخريطة الخارجية
revert-checkout-merge-commit-can-t = يتعذّر فحص إيداع الدمج
revert-checkout-merge-s-range-can = يتعذّر فحص نطاق الدمج
revert-checkout-merge-s-linear-commit = يتعذّر فحص النطاق الخطي لإيداعات هذا الدمج
revert-checkout-revert-commit-couldn-t = تعذّر إنشاء إيداع التراجع؛ افحص محتوى التراجع وإعدادات الإيداع على هذا الحاسوب
revert-checkout-files-revert-touches-can-2 = يتعذّر فحص الملفات التي يمسّها التراجع
revert-checkout-revert-conflicts-with-later = يتعارض التراجع مع تغييرات لاحقة؛ افحص الملفات المتعارضة
revert-checkout-revert-commit-can-t = يتعذّر فحص إيداع التراجع
revert-checkout-later-commits-conflicting-files = يتعذّر فحص الإيداعات اللاحقة للملفات المتعارضة
revert-checkout-conflicting-files-commit-record = سجل إيداعات الملفات المتعارضة غير مكتمل

## Runtime: lib
lib-task-baseline-or-implementing = المهمة أو خط الأساس أو الدور المنفّذ مفقود
lib-phase-or-role-settings = إعدادات المرحلة أو الدور مفقودة
lib-implementing-role-can-t = لا يستطيع الدور المنفّذ أن يراجع نفسه مراجعة مستقلة
lib-dispatch-scope-must-use = يجب أن يستخدم نطاق الإسناد أسماء ملفات نسبية إلى المستودع
lib-phase-dependencies-have-cycle = في تبعيات المراحل حلقة، أو تشير إلى مرحلة غير معروفة
lib-unknown-phase = مرحلة غير معروفة
lib-task-isn-t-ready = المهمة غير جاهزة، أو للـ worktree كاتب بالفعل
lib-dependency-hasn-t-delivered = لم تسلّم إحدى التبعيات بعد
lib-no-matching-active-phase = لا توجد مرحلة نشطة أو دليل تسليم مطابق
lib-what-was-actually-written = ما كُتب فعلًا يتجاوز نطاق هذه المرحلة
lib-stop-current-writer-first = أوقف الكاتب الحالي أولًا
lib-all-implementation-handovers-must = يجب أن ينتهي كل التنفيذ وكل عمليات تسليم المهمة أولًا
lib-review-identity-read-only = هوية المراجعة أو اللقطة للقراءة فقط أو الأدلة غير متطابقة
lib-reviews-aren-t-all = لم تصل كل المراجعات بعد
lib-net-changes-go-outside = التغييرات الصافية تتجاوز النطاق
lib-review-didn-t-pass = لم تجتز المراجعة، أو انتهت صلاحيتها، أو تنقصها اختبارات مطلوبة

## Runtime: run_host/map_work
map-work-there-s-already-map = توجد مهمة رسم خريطة بالفعل
map-work-there-s-already-map-2 = توجد مهمة إصلاح خريطة بالفعل
map-work-draw-architecture-map = ارسم خريطة البنية
map-work-update-map-match-code = تحديث الخريطة: { $steps_count ->
    [zero] { $steps_count } خطوات لا تطابق
    [one] خطوة واحدة لا تطابق
    [two] خطوتان لا تطابقان
    [few] { $steps_count } خطوات لا تطابق
    [many] { $steps_count } خطوةً لا تطابق
   *[other] { $steps_count } خطوة لا تطابق
} الكود
map-work-delivery-includes-steps-outside = يتضمن التسليم خطوات خارج نطاق هذا الإصلاح
map-work-map-has-no-stages = ليس في الخريطة أقسام
map-work-step-has-no-id = خطوة بلا معرّف
map-work-fixing-map-must-keep = يجب أن يحافظ إصلاح الخريطة على معرّفات الخطوات؛ والخطوة المحذوفة يجب أن تذكر إلى أين ذهبت
map-work-step-change-no-longer = خطوة يجب تغييرها لم تعد على الخريطة المرشّحة
map-work-map-s-retirement-record = سجل الخطوات المتقاعدة في الخريطة غير صالح
map-work-deleted-step-must-move = يجب أن تنتقل الخطوة المحذوفة إلى سجل الخطوات المتقاعدة وتذكر إلى أين ذهبت
map-work-map-fix-goes-beyond = يتجاوز إصلاح الخريطة الخطوات المدرجة

## Runtime: run_host/worktask
worktask-not-valid-checkpoint-number = رقم نقطة حفظ غير صالح
worktask-task-round-has-no = لا توجد نقطة الحفظ هذه في جولة المهمة هذه
worktask-checkpoint-file-missing = ملف نقطة الحفظ مفقود
worktask-checkpoint-file-changed = تغيّر ملف نقطة الحفظ
worktask-worktree-changed-while-taking = تغيّر الـ worktree أثناء أخذ نقطة الحفظ
worktask-not-valid-checkpoint-file = ليس ملف نقطة حفظ صالحًا
worktask-checkpoint-numbers-are-used = نفدت أرقام نقاط الحفظ
worktask-unknown-watch-state = حالة مراقبة غير معروفة
worktask-read-path-outside-task = مسار القراءة خارج worktree المهمة
worktask-worktree-changed-while-watching = تغيّر الـ worktree أثناء المراقبة
worktask-worktree-changed-while-checking = تغيّر الـ worktree أثناء فحص المراجعة

## Runtime: run_host/handoff
handoff-hand-over-needs-new = يحتاج تسليم المهمة إلى نموذج جديد ومذكرة تسليم
handoff-only-stopped-task-or = لا يمكن تسليم إلا مهمة متوقفة، أو مهمة أُعيدت مرحلتها
handoff-unknown-implementation-phase = مرحلة تنفيذ غير معروفة
handoff-model-effort-haven-t = لم يتغيّر النموذج ولا الجهد؛ استخدم «متابعة» بدلًا من ذلك
handoff-hand-over-runner-same = منفّذ التسليم هو نفسه نموذج المراجعة المستقلة المجمّد
handoff-no-delivery-yet = لا تسليم بعد
handoff-frozen-task-missing = المهمة المجمّدة مفقودة
handoff-hand-over-file-name = اسم ملف التسليم غير صالح
handoff-hand-over-settings-path = مسار إعدادات التسليم غير صالح
handoff-hand-over-settings-don = إعدادات التسليم لا تطابق الإيصال المجمّد

## Runtime: acceptance
acceptance-review-verdict-includes-items = يتضمن حكم المراجعة بنودًا خارج نطاق هذه المرحلة.
acceptance-item-verdict-given-twice = البند { $key }: أُعطي الحكم مرتين.
acceptance-item-enter-review-reason = البند { $key }: أدخل سبب المراجعة.
acceptance-item-review-verdict-missing = البند { $key }: حكم المراجعة مفقود.
acceptance-each-acceptance-condition-can = لا يمكن أن يكون لكل شرط قبول إلا سبب اعتماد واحد.
acceptance-phase-judged-not-passed = حكمت إحدى المراحل بأنه لم يجتز.
acceptance-phase-still-has-no = لا تزال إحدى المراحل بلا حكم مراجعة.
acceptance-every-phase-judged-not = حكمت كل المراحل بأنه لا ينطبق أو تعذّر عليها التحقق منه؛ أدخل سبب اعتماد.
acceptance-passed-no-sign-off = اجتاز؛ لا حاجة إلى سبب اعتماد.
acceptance-signed-off-reason-recorded = اعتُمد؛ السبب مسجّل.
acceptance-item = البند { $key }: { $problem }
acceptance-sign-off-reasons-include = تتضمن أسباب الاعتماد بنودًا خارج هذه المهمة.

## Runtime: run_host/external
external-external-map-mark-doesn = علامة الخريطة الخارجية هذه لا تخص المشروع الحالي
external-external-map-over-material = الخريطة الخارجية تتجاوز حد هذه المادة؛ قسّمها، أو عدّل نسخة المهمة يدويًّا
external-external-map-delivery-over = تسليم الخريطة الخارجية يتجاوز حد الحجم
external-external-map-delivery-s = ملف JSON لتسليم الخريطة الخارجية غير صالح. { $e }
external-external-map-delivery-s-2 = مذكرة تسليم الخريطة الخارجية مفقودة
external-external-map-delivery-missing = ينقص تسليم الخريطة الخارجية كائن الرقعة المتفق عليه
external-external-map-patch-can = لا يمكن لرقعة الخريطة الخارجية تغيير مساحة العمل أو إصدار التنسيق
external-external-map-copy-changed = تغيّرت نسخة الخريطة الخارجية

## Runtime: run_host/exchange
exchange-external-system-s-name = اسم النظام الخارجي غير صالح
exchange-enter-external-task-number = أدخل رقم المهمة الخارجية أو رابطها على الويب
exchange-external-link-isn-t = الرابط الخارجي ليس بالتنسيق الصحيح
exchange-external-link-must-be = يجب أن يكون الرابط الخارجي عنوان صفحة مهمة دون بيانات اعتماد أو معلمات استعلام
exchange-external-number-has-characters = في الرقم الخارجي أحرف غير صالحة
exchange-external-reference-isn-t = المرجع الخارجي غير مرتبط بمهمة من هذا المشروع، أو هناك عدد كبير جدًّا منها
exchange-each-task-keeps-at = تحتفظ كل مهمة بـ 64 مرجعًا خارجيًّا على الأكثر

## Runtime: limits
limits-enter-whole-number-from = أدخل عددًا صحيحًا من 1 إلى 4294967295 للحد؛ اتركه فارغًا لعدم وضع حد.
limits-enter-whole-number-above = أدخل عددًا صحيحًا أكبر من الصفر للحد؛ اتركه فارغًا لعدم وضع حد.

## Runtime: run_host/diff
diff-not-valid-phase-file = ليس ملف مرحلة صالحًا
diff-not-valid-phase-changes = ليس ملف تغييرات مرحلة صالحًا
diff-phase-s-changes-don = تغييرات المرحلة لا تطابق إيصال الخدمة الخلفية

## Runtime: run_host/review/required
review-required-map-check-run-by = تشغّل الخدمة الخلفية فحص الخريطة؛ لا حاجة إلى تحديد أمر
review-required-result-required-test-has = انتهت صلاحية نتيجة الاختبار المطلوب { $name }: تغيّر الـ worktree بعد تشغيله. شغّل الاختبار مرة أخرى، ثم ابدأ المراجعة.
review-required-required-test-has-no = ليس للاختبار المطلوب { $name } نتيجة قابلة للاستخدام بعد. شغّل الاختبار أولًا، ثم ابدأ المراجعة.

## Runtime: run_host/review
review-phase-s-changes-for = تغييرات هذه المرحلة للمراجعة بالمواد تتجاوز 96 كيلوبايت؛ قسّم المرحلة، أو اختر مراجعة يمكنها النظر في الـ worktree نفسه
review-external-map-s-differences = فروق الخريطة الخارجية تتجاوز حد المواد؛ راجع يدويًّا أو قسّم المرحلة
review-give-valid-verdict-reason = أعطِ حكمًا وسببًا صالحين لكل شرط قبول في هذه المرحلة.

## Runtime: run_host/integrate
integrate-writing-task-log-failed = { $err }؛ فشلت كتابة سجل المهمة: { $store }
integrate-git-operation-done-but = { $reason }؛ تمت عملية Git، لكن فشلت كتابة سجل المهمة: { $error }
integrate-external-map-updated-backup = حُدّثت الخريطة الخارجية، والنسخة الاحتياطية { $backup }؛ فشلت كتابة السجل: { $error }

## Runtime: integration/proof
integration-proof-file-path-isn-t = مسار الملف ليس بترميز UTF-8

## Map check
check-needs-list-text = يحتاج { $k } إلى قائمة نصوص
check-needs-non-empty-text = يحتاج { $k } إلى نص غير فارغ
check-outside-source-root = { $id }: خارج جذر المصدر { $file }
check-file-not-found = { $id }: الملف غير موجود { $file }
check-can-t-be-found = { $id }: تعذّر العثور على { $join } في { $file } ({ $anchor })
check-criteria-accepts-only-io = لا يقبل criteria إلا io وinvariants وbudget وred_lines
check-needs-file-symbol = يحتاج إلى ملف:رمز · { $r }
check-function-both-belongs-flow = دالة تنتمي إلى التدفق وفي الوقت نفسه معلَّمة بأنها خارجه: { $r }
check-decision-needs-valid-step = يحتاج القرار إلى معرّف خطوة صالح
check-map-has-no-steps = ليس في الخريطة خطوات بعد
check-role-agent-can-only = الدور { $id }: لا يمكن أن يكون الوكيل إلا codex أو claude أو gemini
check-role-hand-over-document = الدور { $id }: مستند التسليم { $brief } غير موجود
check-project-project-name-missing = project (اسم المشروع) مفقود
check-code-root-doesn-t = جذر الكود غير موجود: { $root }
check-module-id-can-use = لا يمكن أن يحتوي معرّف الوحدة «{ $id }» إلا على أحرف صغيرة وأرقام وشرطات
check-module-id-used-twice = معرّف الوحدة { $id } مستخدم مرتين
check-module-has-no-name = الوحدة { $id } بلا اسم
check-stage-id-must-be = يجب أن يكون معرّف القسم «{ $sid }» حرفًا كبيرًا واحدًا أو حرفين
check-stage-id-used-twice = معرّف القسم { $sid } مستخدم مرتين
check-stage-has-no-name = القسم { $sid } بلا اسم
check-stage-s-isn-t = { $k } { $shown } للقسم { $sid } ليس في { $group }
check-step-id-must-start = يجب أن يبدأ معرّف الخطوة «{ $id }» بحرف قسمها { $sid } يليه رقم
check-step-id-used-twice = معرّف الخطوة { $id } مستخدم مرتين
check-step-id-retired-can = معرّف الخطوة { $id } متقاعد ولا يمكن استخدامه مرة أخرى
check-has-no = ليس لـ { $id } قيمة { $k }
check-has-no-code-location = ليس لـ { $id } موضع كود (code)
check-module-which-refers-isn = الوحدة { $mid } التي يشير إليها { $id } ليست في modules
check-in-isn-t-stage = { $end } «{ $id }» في { $k } ليس معرّف قسم أو خطوة أو وحدة
check-module-s-via-isn = قيمة via «{ $v }» للوحدة { $id } ليست معرّف وحدة
check-history-entry-needs-object = يحتاج إدخال السجل إلى كائن وقائمة معرّفات
check-in-change-record-isn = { $id } الوارد في سجل التغيير { $txt } ليس على الخريطة
check-module = الوحدة { $id }
check-settings-source-outside-source = settings_source خارج جذر المصدر: { $file }
check-file-in-settings-source = ملف في settings_source غير موجود: { $file }
check-setting-can-t-be = { $id }: تعذّر العثور على الإعداد { $k } في { $files }
check-incomplete = لم يكتمل التحقق من الخريطة
check-source-changed = تغيرت بعض الملفات أثناء التحقق. احفظ التغييرات ثم أعد المحاولة.
check-structure-check-passed-older =
    اجتاز فحص البنية. تستخدم مواضع الكود القديمة الفحص المتوافق؛ اطّلع على المراسي غير المتحقق منها بالأمر anchors status.
    {""}
check-map-code-don-t =
    الخريطة والكود غير متطابقين:
    {""}

## Map updates (service)
update-text = { $label }: { $shown }
update-cleared = { $label }: (مُسح)
update-name = الاسم
update-where = المكان
update-handoff = التسليم
update-handoff-note = ملاحظة التسليم
update-tag = الوسم
update-what-does-now = ما تفعله الآن
update-subheading = عنوان فرعي
update-what-does = ما تفعله
update-group = المجموعة
update-project-name = اسم المشروع
update-one-line-summary = ملخص في سطر واحد
update-text-2 = { $text } { $text2 }: { $steps ->
    [zero] { $steps } خطوات
    [one] خطوة واحدة
    [two] خطوتان
    [few] { $steps } خطوات
    [many] { $steps } خطوةً
   *[other] { $steps } خطوة
}{ $as_bool }
update-main-path = {" "}(المسار الرئيسي)
update-text-3 = { $count ->
    [zero] { $count } روابط
    [one] رابط واحد
    [two] رابطان
    [few] { $count } روابط
    [many] { $count } رابطًا
   *[other] { $count } رابط
}، { $count2 ->
    [zero] { $count2 } حلقات
    [one] حلقة واحدة
    [two] حلقتان
    [few] { $count2 } حلقات
    [many] { $count2 } حلقةً
   *[other] { $count2 } حلقة
}، { $count3 ->
    [zero] { $count3 } مخارج
    [one] مخرج واحد
    [two] مخرجان
    [few] { $count3 } مخارج
    [many] { $count3 } مخرجًا
   *[other] { $count3 } مخرج
}؛ { $modules ->
    [zero] { $modules } واجهات
    [one] واجهة واحدة
    [two] واجهتان
    [few] { $modules } واجهات
    [many] { $modules } واجهةً
   *[other] { $modules } واجهة
}
update-new-stage = قسم جديد { $text } «{ $text2 }»
update-stage-renumbered-as = أُعيد ترقيم القسم { $text } «{ $text2 }» إلى { $text3 }
update-order-steps-in-stage = تغيّر ترتيب الخطوات في القسم { $text } «{ $text2 }»
update-stage-changed = القسم { $text } «{ $text2 }»: تغيّر { $k }
update-stage-removed = حُذف القسم { $text } «{ $text2 }»
update-new-step-in-stage = خطوة جديدة «{ $text }» في القسم { $sid }، الكود { $key }
update-step-moved-from-stage = نُقلت الخطوة «{ $text }» من القسم { $was_sid } «{ $stage_name }» إلى القسم { $sid } «{ $stage_name2 }»
update-step-code-locations-changed = الخطوة «{ $text }»: تغيّرت مواضع الكود
update-step-interfaces-used-changed = الخطوة «{ $text }»: تغيّرت الواجهات المستخدمة
update-step-removed-was-in = حُذفت الخطوة «{ $text }» (كانت في القسم { $sid })
update-new-interface = واجهة جديدة «{ $text }»
update-interface-how-s-recognized = الواجهة «{ $text }»: تغيّرت طريقة التعرّف عليها أو ما تمرّ عبره
update-interface-removed = حُذفت الواجهة «{ $text }»
update-links = الروابط
update-loops = الحلقات
update-exits = المخارج
update-lanes = مسارات التنفيذ
update-systems = الأنظمة
update-start = البداية
update-changed = تغيّر { $label }
update-text-4 = { $more ->
    [zero] { $more } أخرى
    [one] واحد آخر
    [two] اثنان آخران
    [few] { $more } أخرى
    [many] { $more } أخرى
   *[other] { $more } أخرى
}
update-how-stages-steps-are = كيف تُرتَّب الأقسام والخطوات
update-map-s-name-summary = اسم الخريطة وملخصها
update-stage-name-description = القسم { $text } «{ $text2 }»: الاسم والوصف
update-step-name-description = الخطوة { $text } «{ $text2 }»: الاسم والوصف
update-interface-name-description = الواجهة «{ $text }»: الاسم والوصف
update-map-update-isn-t = تحديث الخريطة ليس خريطة
update-stage-no-longer-on = لم يعد ذلك القسم على الخريطة
update-stage-no-longer-in = لم يعد ذلك القسم في تحديث الخريطة
update-step-no-longer-in = لم تعد تلك الخطوة في تحديث الخريطة
update-step-no-longer-on = لم تعد تلك الخطوة على الخريطة
update-interface-no-longer-in = لم تعد تلك الواجهة في تحديث الخريطة
update-interface-no-longer-on = لم تعد تلك الواجهة على الخريطة
update-map-update-entry-isn = إدخال تحديث الخريطة هذا غير معروف

## Library: proposal
proposal-each-difference-needs-object = يحتاج كل فرق إلى كائن
proposal-difference-key-has-spaces = في مفتاح فرق مسافات في البداية أو النهاية
proposal-map-change-has-operation = في تغيير الخريطة { $key } عملية أو محتوى غير معروف
proposal-id-has-spaces-at = في معرّف مسافات في البداية أو النهاية
proposal-in-use-or-retired = { $id } مستخدم أو متقاعد
proposal-isn-t-valid-stage = { $id } ليس معرّف قسم أو خطوة صالحًا
proposal-new-step-needs-code = تحتاج الخطوة الجديدة إلى موضع كود
proposal-not-valid-module-id = معرّف وحدة غير صالح
proposal-code-location-must-be = يجب أن يكون موضع الكود داخل جذر المصدر
proposal-step-can-t-be = لا يمكن إحالة الخطوة { $id } إلى التقاعد
proposal-handoff-refers-stage-doesn = يشير handoff إلى قسم غير موجود
proposal-remove-needs-true-or = يحتاج remove إلى true أو false
proposal-unknown-kind-flow = نوع تدفق غير معروف
proposal-several-differences-change-same = عدة فروق تغيّر التدفق نفسه { $slot }
proposal-difference-refers-doesn-t = الفرق الذي يشير إليه غير موجود
proposal-retirement-destination-doesn-t = وجهة التقاعد غير موجودة أو متقاعدة
proposal-interface-module-refers-doesn = وحدة الواجهة التي يشير إليها غير موجودة
proposal-flow-refers-something-doesn = يشير التدفق إلى شيء غير موجود أو متقاعد
proposal-flow-remove-doesn-t = التدفق المراد حذفه غير موجود
proposal-proposal-key-missing = مفتاح الاقتراح مفقود
proposal-workspace-path-must-be = يجب أن يكون مسار مساحة العمل بترميز UTF-8
proposal-needs-approve-or-reject = يحتاج إلى approve أو reject
proposal-map-changed-after-review = تغيّرت الخريطة بعد المراجعة؛ افحص مرة أخرى
proposal-proposal-s-version-changed = تغيّر إصدار الاقتراح، أو عولج بالفعل
proposal-proposal-doesn-t-belong = الاقتراح لا يخص المشروع ومساحة العمل اللذين رُوجعا

## Library: module_edit
module-edit-file-not-found = الملف { $file } غير موجود
module-edit-outside-source-folder = خارج مجلد المصدر
module-edit-enter-full-symbol-name = أدخل الاسم الكامل للرمز: { $raw }
module-edit-outside-worktree = خارج الـ worktree
module-edit-repo-only-for-checking = الخيار ‎--repo للفحص والاطلاع فقط. لإضافة وحدة، اختر الخريطة التي تُكتب بـ ‎--map.
module-edit-module-added = أُضيفت الوحدة { $trim }
module-edit-module-id-must-start = يجب أن يبدأ معرّف الوحدة بحرف صغير أو رقم، وألّا يحتوي إلا على أحرف صغيرة وأرقام وشرطات.
module-edit-map-already-has-id = في الخريطة المعرّف { $id } بالفعل؛ اختر معرّف وحدة آخر.
module-edit-module-id-retired-use = معرّف الوحدة { $id } متقاعد؛ استخدم معرّفًا جديدًا.
module-edit-related-step-can-t = تعذّر العثور على الخطوة المرتبطة { $step }؛ حدّث الخريطة واختر مرة أخرى.
module-edit-modules-needs-list = يحتاج modules إلى قائمة
module-edit-stages-missing = stages مفقود
module-edit-nodes-missing = nodes مفقود
module-edit-step-not-found = الخطوة غير موجودة
module-edit-code-needs-non-empty = يحتاج code إلى نص غير فارغ
module-edit-file-not-found-2 = الملف { $f } غير موجود
module-edit-choose-function = اختر دالة
module-edit-outside-source-root = خارج جذر المصدر
module-edit-function-already-on-map = الدالة موجودة على الخريطة بالفعل
module-edit-code-reference-missing = مرجع الكود مفقود
module-edit-function-can-t-be = الدالة: تعذّر العثور على { $join } في { $file } ({ $projection })
module-edit-anchors-needs-list = يحتاج anchors إلى قائمة
module-edit-new-style-symbol-anchor = يحتاج مرسى الرمز بالأسلوب الجديد إلى فحص المصدر
module-edit-code-needs-list = يحتاج code إلى قائمة
module-edit-excluded-functions-needs-list = يحتاج excluded_functions إلى قائمة

## Library: worktree/external
worktree-external-map-was-changed-again = غُيّرت الخريطة مرة أخرى بعد الدمج
worktree-external-map-backup-from-before = يتعذّر فحص النسخة الاحتياطية للخريطة من قبل الدمج
worktree-external-map-backup-from-before-2 = تعذّرت قراءة النسخة الاحتياطية للخريطة من قبل الدمج
worktree-external-original-map-s-binding = يتعذّر فحص ربط الخريطة الأصلية
worktree-external-map-backup-from-before-3 = النسخة الاحتياطية للخريطة من قبل الدمج لا تطابق سجل الإسناد
worktree-external-external-map-can-t = تعذّر قفل الخريطة الخارجية
worktree-external-map-from-before-revert = تعذّر وضع الخريطة السابقة للتراجع جانبًا
worktree-external-restoring-map-backup-can = تعذّر تحضير استعادة النسخة الاحتياطية للخريطة
worktree-external-map-backup-can-t = تعذّرت استعادة النسخة الاحتياطية للخريطة
worktree-external-restored-map-can-t = يتعذّر فحص الخريطة المستعادة
worktree-external-restored-map-s-content = يحتاج محتوى الخريطة المستعادة إلى فحص جديد
worktree-external-map-folder-missing = مجلد الخريطة مفقود
worktree-external-external-map-changed-during = تغيّرت الخريطة الخارجية أثناء المقارنة
worktree-external-map-difference-output-missing = مخرجات فروق الخريطة مفقودة
worktree-external-external-map-comparison-failed = فشلت مقارنة الخريطة الخارجية، أو تغيّر محتواها
worktree-external-map-name-missing = اسم الخريطة مفقود
worktree-external-external-map-s-binding = تغيّر ربط الخريطة الخارجية
worktree-external-external-map-s-review = انتهت صلاحية ورقة مراجعة الخريطة الخارجية؛ راجع مرة أخرى
worktree-external-external-map-s-content = محتوى الخريطة الخارجية لا يطابق التأكيد
worktree-external-original-map-changed-before = تغيّرت الخريطة الأصلية قبل الحفظ

## Library: board
board-archmap-task-root-must = يجب أن يكون ARCHMAP_TASK_ROOT مسارًا مطلقًا
board-task-folder-can-t = لا يمكن استخدام مجلد المهمة
board-task-folder-must-be = يجب أن يكون مجلد المهمة خارج مساحة العمل الأصلية
board-dispatch-lock-path-out = مسار قفل الإسناد خارج الحدود
board-another-dispatch-review-being = يجري تأكيد مراجعة إسناد أخرى؛ حاول مرة أخرى: { $e }
board-waiting-for-phase-start = بانتظار بدء المرحلة
board-run-state-recorded-current = سُجّلت حالة التشغيل؛ لم تتحقق منها العملية الحالية
board-self-reported-activity-current = نشاط أبلغ عنه الوكيل؛ لم تتحقق منه العملية الحالية
board-task-map-missing = خريطة المهمة مفقودة
board-task-workspace-missing = مساحة عمل المهمة مفقودة
board-task-folder-can-t-2 = تعذّرت قراءة مجلد المهمة: { $e }
board-task-folder-can-t-3 = تعذّر الوصول إلى مجلد المهمة: { $e }
board-task-entry-can-t = تعذّرت قراءة إدخال مهمة: { $e }
board-text = { $id }: { $e }
board-task-folder-s-link = رابط مجلد المهمة خارج الحدود
board-task-metadata-out-bounds = البيانات الوصفية للمهمة خارج الحدود
board-task-map-isn-t = خريطة المهمة ليست في الـ worktree المسجّل
board-task-round-file-out = ملف جولة المهمة خارج الحدود

## Library: context
context-bytes = { $label } { $bytes } بايت
context-what-would-be-sent = ما سيُرسل حجمه { $total } بايت، وهو يتجاوز حد { $LIMIT } بايت ({ $breakdown }). اختر خطوات أو ملفات أقل وحاول مرة أخرى.
context-attachment-looks-like-holds = يبدو أن المرفق «{ $join }» يحتوي على سر؛ أكّد قبل الإرسال.
context-text = »، «
context-untitled = بلا عنوان
context-selected-map-steps-are = خطوات الخريطة المحددة لم تعد صالحة
context-text-2 = { $direction } من { $from } · { $id } { $title }
context-attachment = { $label } (المرفق { $index })
context-attachment-can-t-be = تعذّرت قراءة المرفق «{ $label }»: { $error }

## Library: map_edit
map-edit-path-can-t-be = لا يمكن كتابة المسار بترميز UTF-8
map-edit-user-data-folder-can = تعذّر العثور على مجلد بيانات المستخدم
map-edit-workspace-mismatch-task-bound = WORKSPACE_MISMATCH: المهمة مرتبطة بالـ worktree الخاص بها فقط
map-edit-workspace-mismatch-edit-commands = WORKSPACE_MISMATCH: أوامر التحرير مرتبطة بخريطة المهمة الحالية فقط
map-edit-workspace-mismatch-only-task = WORKSPACE_MISMATCH: لا يمكن كتابة إلا خريطة المهمة
map-edit-needs-non-empty-text = يحتاج { $label } إلى نص غير فارغ
map-edit-needs-list-text = يحتاج { $label } إلى قائمة نصوص
map-edit-map-needs-object = تحتاج الخريطة إلى كائن
map-edit-history-needs-list = يحتاج history إلى قائمة
map-edit-question-already-has-another = للسؤال إجابة أخرى بالفعل
map-edit-map-was-switched-or = بُدّلت الخريطة أو تغيّرت؛ افتحها مرة أخرى
map-edit-map-path-has-no = ليس لمسار الخريطة مجلد أصل
map-edit-map-changed-while-editing = تغيّرت الخريطة أثناء التحرير

## Library: proposal/approval
proposal-approval-task-map-missing = خريطة المهمة مفقودة
proposal-approval-task-worktree-missing = worktree المهمة مفقود
proposal-approval-approval-record-from-current = تعذّر العثور على سجل الموافقة من مساحة العمل الحالية
proposal-approval-proposal-has-newer-version = للاقتراح إصدار أحدث أو سُحب؛ راجعه مرة أخرى
proposal-approval-do-difference-doesn-t = فرق عنصر قائمة الأعمال لا يطابق العنصر الأصلي الموافَق عليه
proposal-approval-do-target-doesn-t = هدف عنصر قائمة الأعمال لا يطابق النطاق الموافَق عليه
proposal-approval-map-has-no-stages = ليس في الخريطة أقسام
proposal-approval-object-or-its-stage = الكائن أو قسمه غير مطابق
proposal-approval-differs-from-what-was = { $field } يختلف عمّا وُوفق عليه
proposal-approval-approved-relation-missing = علاقة { $field } الموافَق عليها { $text } مفقودة
proposal-approval-step-still-in-use = الخطوة لا تزال مستخدمة، أو وجهة التقاعد غير مطابقة
proposal-approval-stage-handoff-doesn-t = تسليم القسم غير مطابق
proposal-approval-flow-differs-from-what = التدفق يختلف عمّا وُوفق عليه
proposal-approval-unknown-approval-operation = عملية موافقة غير معروفة
proposal-approval-checked = تم الفحص

## Library: anchors
anchors-source-check-didn-t = لم يجد فحص المصدر الملف
anchors-settings-format-has-no = لا يوجد محوّل لتنسيق الإعدادات
anchors-setting-repeated-or-doesn = الإعداد مكرر أو غير موجود
anchors-checked-file-location-or = فُحص موقع الملف أو مفتاح الإعداد
anchors-not-enough-coverage-confirm = التغطية غير كافية لتأكيد التعريف
anchors-several-definitions-match = تتطابق عدة تعريفات
anchors-candidate-has-no-separate = ليس للمرشّح دليل مستقل على النقل أو إعادة التسمية
anchors-original-signature-gone-overload = اختفى التوقيع الأصلي؛ تحتاج هوية التحميل الزائد إلى تأكيد
anchors-language-or-fingerprint-version = اللغة أو إصدار البصمة غير مطابق
anchors-fingerprint-baseline-used-missing = البصمة التي استخدمها خط الأساس مفقودة
anchors-only-definition-was-found = عُثر على التعريف فقط؛ لم يتأكد تطابق التنفيذ
anchors-checked-against-definition-available = فُحص مقابل التعريف والبصمات المتاحة
anchors-older-code-location-not = { $c } · موضع كود قديم لم يُرحَّل بعد
anchors-anchors-must-be-array = يجب أن يكون anchors مصفوفة
anchors-repeated-anchor-or-code = مرسى مكرر، أو code يتعارض مع إسقاط المراسي

## Library: evidence
evidence-workspace-file-can-t = تعذّر العثور على ملف مساحة العمل
evidence-needs-non-empty-text = يحتاج { $key } إلى نص غير فارغ
evidence-junit-xml-isn-t = ملف JUnit XML غير سليم البنية: { $e }
evidence-needs-junit-testsuite-testsuites = يحتاج إلى testsuite/testsuites من JUnit
evidence-testcase-name-needs-non = يحتاج testcase.name إلى نص غير فارغ
evidence-evidence-file-doesn-t = ملف الدليل غير موجود
evidence-interface-module-doesn-t = وحدة الواجهة غير موجودة
evidence-not-valid-kind-evidence = نوع دليل غير صالح
evidence-source-changed-while-reading = تغيّر المصدر أثناء قراءة الدليل
evidence-map-changed-check-module = تغيّرت الخريطة؛ افحص الوحدة مرة أخرى.
evidence-question-isn-t-in = السؤال ليس في مساحة العمل هذه
evidence-decision-record-can-t = تعذّر العثور على سجل القرار

## Library: worktree
worktree-dispatch-needs-clean-git = يحتاج الإسناد إلى مساحة عمل Git نظيفة؛ أودِع التغييرات أو ضعها في stash أولًا.
worktree-git-operation-in-progress = لا تزال عملية Git جارية ({ $state }). تحقّق من git status قبل المتابعة.
worktree-needs-root-folder-git = يحتاج إلى المجلد الجذر لمساحة عمل Git
worktree-external-name-collision = يتطابق اسم الملف المعدّل @external-map في المستودع مع علامة الخريطة الخارجية. اترك هذا الملف دون تغيير في هذه المهمة.
worktree-map-isn-t-committed = الخريطة غير مودَعة
worktree-task-folder-must-be = يجب أن يكون مجلد المهمة خارج مساحة العمل
worktree-git-path-too-long = يتعذّر على Git لنظام Windows فتح شجرة العمل في هذا المسار. اختر مسارًا أقصر لمجلد بيانات المهام.
worktree-map-path-has-no = ليس لمسار الخريطة اسم ملف
worktree-original-branch-changed-during = تغيّر الفرع الأصلي أثناء الإسناد؛ الـ worktree محفوظ في { $folder }
worktree-git-snapshot-failed = فشلت لقطة Git: { $from_utf8_lossy }
worktree-task-folder-path-isn = مسار مجلد المهمة ليس بترميز UTF-8
worktree-not-valid-git-object = معرّف كائن Git غير صالح

## Library: preview
preview-proposal-s-target-stage = القسم الهدف للاقتراح غير موجود
preview-nodes-needs-list = يحتاج nodes إلى قائمة
preview-flow-needs-list = يحتاج التدفق إلى قائمة
preview-unknown-proposal-operation = عملية اقتراح غير معروفة
preview-task-map-path-missing = مسار خريطة المهمة مفقود
preview-approved-proposal-version-can = تعذّر العثور على إصدار الاقتراح الموافَق عليه
preview-file-has-no-function = ليس في هذا الملف تعريف دالة يمكن التحقق منه
preview-static-call-graph-covers = مخطط الاستدعاءات الثابت محدود التغطية؛ قد ينقصه الإرسال أثناء التشغيل والتعريفات الخارجية
preview-preview-includes-unknown-id = تتضمن المعاينة معرّفًا غير معروف

## Library: repo_group/git
repo-group-git-already-exists-choose-another = { $into } موجود بالفعل؛ اختر مجلدًا آخر.
repo-group-git-branch-name-isn-t = اسم الفرع غير صحيح.
repo-group-git-git-can-t-be = تعذّر العثور على Git: { $e }
repo-group-git-cloning-didn-t-succeed = لم ينجح الاستنساخ: { $from_utf8_lossy }
repo-group-git-checking-for-updates-didn = لم ينجح البحث عن التحديثات: { $from_utf8_lossy }
repo-group-git-git-s-answer-can = تعذّرت قراءة رد Git: { $counts }
repo-group-git-you-have-uncommitted-changes = لديك تغييرات غير مودَعة؛ أودِعها قبل السحب.
repo-group-git-branch-has-no-remote = ليس لهذا الفرع فرع بعيد، فلا يوجد مكان للسحب منه.
repo-group-git-both-sides-have-new = لدى الطرفين إيداعات جديدة؛ ادمجها في Git. لا يتم الدمج تلقائيًا.

## Library: board/native
board-native-task-record-out-bounds = سجل المهمة خارج الحدود
board-native-original-map-path-missing = مسار الخريطة الأصلية مفقود
board-native-worktree-path-missing = مسار الـ worktree مفقود
board-native-task-worktree-or-map = worktree المهمة أو خريطتها خارج الحدود
board-native-not-valid-task-number = رقم مهمة غير صالح
board-native-dispatch-number-or-role = رقم الإسناد أو سجل الدور غير صالح

## Library: overlay
overlay-outside-agent = وكيل خارجي
overlay-works-in-workspace-as = يعمل في مساحة العمل هذه (حسب قول الوكيل)
overlay-active-in-workspace = نشط في مساحة العمل هذه
overlay-has-open-question-waiting = لديه سؤال مفتوح، بانتظار التأكيد

## Library: repo_group/system
repo-group-system-maybe = ربما: { $kind } { $key }
repo-group-system-system-map = خريطة النظام
repo-group-system-system-map-links-between = خريطة نظام من { $parts_count ->
    [zero] { $parts_count } مستودعات
    [one] مستودع واحد
    [two] مستودعين
    [few] { $parts_count } مستودعات
    [many] { $parts_count } مستودعًا
   *[other] { $parts_count } مستودع
}: { $join }. تُستنتج الروابط بين المستودعات من الكود؛ وما عُلّم بـ «ربما» غير مؤكد.

## Library: agents/catalog
agents-catalog-model-list-too-large = قائمة النماذج كبيرة جدًّا
agents-catalog-looking-up-model-list = فشل البحث في قائمة النماذج { $status }
agents-catalog-claude-didn-t-answer = لم يجب Claude عن طلب التحكم بالنموذج
agents-catalog-model-list-isn-t = قائمة النماذج ليست بالتنسيق الصحيح
agents-catalog-client-returned-no-models = لم يُعِد العميل أي نموذج للاختيار

## Library: app_state
app-state-older-version-s-data = يجب أن يكون مجلد بيانات الإصدار القديم مسارًا مطلقًا
app-state-older-version-s-local = تعذّر العثور على مجلد البيانات المحلي للإصدار القديم
app-state-older-project-preferences-need = تحتاج تفضيلات المشروع القديمة إلى كائن JSON
app-state-older-recent-projects-list = قائمة المشاريع الأخيرة القديمة غير صالحة

## Library: lib
lib-workspace-mismatch-source-folder = WORKSPACE_MISMATCH: مجلد المصدر خارج الـ worktree المرتبط

## Library: agents/mod
agents-confinement-not-contained = لم يجتز عزل Codex الفحص على هذا الكمبيوتر، لذلك لم يبدأ أي شيء ({ $mode }: { $seen }). حدّث Codex ثم أعد المحاولة. على Linux، تأكد أيضًا من أن النظام يسمح لـ Codex باستخدام عزل bubblewrap.
agents-confinement-not-stopped = لم يتمكن Coevon من التأكد على هذا الكمبيوتر من أن الإيقاف ينهي أيضًا البرامج المتبقية في الخلفية، لذلك لم يبدأ أي شيء. حدّث Codex ثم أعد المحاولة.
agents-mod-role-uses-read-only = يستخدم هذا الدور وصولًا للقراءة فقط إلى الـ worktree
agents-mod-external-task-map-must = يجب أن تكون خريطة المهمة الخارجية نسخة الخدمة الخلفية في مجلد مهمة خاص بها

## Library: change_diff/batch
change-diff-batch-git-path-incomplete = مسار Git غير مكتمل
change-diff-batch-new-path-rename-missing = المسار الجديد لإعادة التسمية مفقود

## Library: anchors/confirm
anchors-confirm-chosen-anchor-couldn-t = تعذّر التحقق من المرسى المختار

## Library: anchors/bind
anchors-bind-enter-full-symbol-name = أدخل الاسم الكامل للرمز

## Library: redact
redact-credentials-hidden = [بيانات الاعتماد مخفية]

## Library: repo_group/file
repo-group-file-repository = المستودع

## Library: repo_group/compare
repo-group-compare-step-no-longer-on = لم تعد هذه الخطوة على الخريطة.

## Library: change_diff
change-diff-parsing-was-cancelled = أُلغي التحليل

## Library: assembly/take
assembly-take-isn-t-on-map = { $id } ليس على الخريطة

## Library: assembly/plan
assembly-plan-new-project-s-map = خريطة المشروع الجديد ليست بالتنسيق الصحيح
assembly-plan-there-s-no-such = لا يوجد قسم كهذا
assembly-plan-only-ways-use-are = الطرق الوحيدة لاستخدامه هي: كما هو، أو بعد إعادة الصياغة، أو للمرجع فقط
assembly-plan-new-project-s-map-2 = خريطة المشروع الجديد لا تحتوي على { $step }
assembly-plan-wasn-t-added-from = لم يُضف { $step } من مستودع آخر

# Team collaboration
menu-team = العمل الجماعي
nav-team = الفريق
nav-team-tip = إعداد الفريق وعرض التشغيل
collab-config = إعداد الفريق
collab-runs = عمليات التشغيل
collab-template = قالب
collab-template-plan = تخطيط + تنفيذ + مراجعة
collab-template-lead = قائد ومنفّذان
collab-template-cross = تنفيذ ومراجعة متقاطعة
collab-template-solo = فردي
collab-apply = تطبيق القالب
collab-replace = استبدال الفريق؟
collab-replace-said = سيحل هذا محل الفريق والتعديلات غير المحفوظة.
collab-import = استيراد الفريق
collab-export = تصدير الفريق
collab-save = حفظ الفريق
collab-validate = التحقق من الإعداد
collab-add-member = إضافة عضو
collab-add-edge = إضافة علاقة
collab-member = عضو
collab-name = الاسم
collab-role = وصف الدور
collab-role-plan = التخطيط والتلخيص
collab-role-implement = التنفيذ
collab-role-review = المراجعة
collab-role-second = تنفيذ المهمة الثانية
collab-client = وكيل
collab-model = النموذج
collab-effort = مستوى الاستدلال
collab-default = افتراضي
collab-permission = الصلاحية
collab-ro = قراءة فقط
collab-ws = يمكن التعديل
collab-read-only-reason = يعمل Claude وAntigravity للقراءة فقط ولا يريان سوى المواد التي تُقدّم إليهما؛ وحده Codex يستطيع تعديل الملفات في نسخة معزولة.
collab-allow = المسارات المسموحة (واحد لكل سطر)
collab-deny = المسارات المحظورة (واحد لكل سطر)
collab-maxseconds = حد الوقت (ثوانٍ)
collab-maxtokens = حد الرموز (اختياري)
collab-maxactions = حد الإجراءات (اختياري)
collab-entry = نقطة الدخول
collab-set-entry = تعيين كنقطة دخول
collab-delete-member = حذف العضو
collab-map-scope = استخدام نطاق الخريطة المحدد
collab-relation = نوع العلاقة
collab-from = من
collab-to = إلى
collab-assign = إسناد
collab-handoff = تسليم
collab-review = مراجعة
collab-rework = إعادة العمل
collab-reverse = عكس
collab-delete-edge = حذف العلاقة
team-send = إرسال إلى الفريق

# Team validation and runs
collab-issue-empty = لا يمكن ترك هذا الحقل فارغًا.
collab-issue-scope = يحتاج العضو القابل للتعديل إلى مسار مسموح غير محظور.
collab-issue-positive = يجب أن يكون الحد موجبًا.
collab-issue-path = استخدم مسارات نسبية للمستودع أو أنماطًا بديلة.
collab-issue-unreachable = لا يمكن الوصول إلى هذا العضو من المدخل؛ أضف علاقة.
collab-issue-member = اختر عضوًا موجودًا.
collab-issue-writer = يجب أن يصل المدخل إلى عضو قابل للتعديل.
collab-issue-edge = لا يمكن تكرار العلاقة أو توجيهها إلى نفسها.
collab-issue-review = يحتاج هذا العضو إلى علاقة مراجعة.
collab-issue-invalid = تحقق من حقول إعداد الفريق المحددة.
collab-file-error = تعذرت قراءة ملف الفريق أو كتابته.
collab-no-runs = لا توجد عمليات تشغيل بعد
collab-ready = جارٍ التحضير
collab-running = جارٍ التشغيل
collab-awaitingconfirmation = بانتظار التأكيد
collab-merging = جارٍ الدمج
collab-merged = تم الدمج
collab-blocked = متعطل
collab-failed = فشل
collab-stopped = متوقف
collab-stop = إيقاف
collab-merge = دمج…
collab-merge-confirm = تأكيد الدمج؟
collab-merge-said = لن تُدمج التغييرات المقترحة في فرعك إلا بعد التأكيد.
collab-accepted = التغييرات المقبولة
collab-rejected = رُفضت التغييرات خارج النطاق
collab-directory-changed = تغير مجلد عملك أثناء التشغيل
collab-pair-limit = بلغت عمليات الذهاب والإياب الحد؛ أُعيد العمل
collab-usage = الاستخدام
collab-input-tokens = رموز الإدخال
collab-output-tokens = رموز الإخراج
collab-unknown = غير معروف
collab-hidden = (مخفي)
collab-summary = التغييرات المرشحة
collab-map-steps = خطوات الخريطة المتأثرة

# Team error messages
collab-team-client-unavailable = هذا الوكيل غير متاح الآن: لم يُثبّت، أو لم يُسجّل الدخول، أو لم يجتز الفحوص.
collab-team-config-invalid = إعداد الفريق غير صالح
collab-team-disabled = العمل الجماعي معطل
collab-team-busy = الفريق مشغول بعملية أخرى
collab-team-brief-empty = اختر عناصر من قائمة الأعمال أو أدخل موجزًا أولًا
collab-team-project-required = افتح مشروعًا أولاً
collab-team-candidate-moved = تغير المرشح؛ راجع من جديد
collab-team-checkout-dirty = توجد تغييرات معلقة؛ رُفض الدمج
collab-team-confirmation-mismatch = انتهت صلاحية التأكيد؛ أعد التأكيد
collab-team-target-moved = تغير الفرع المستهدف؛ رُفض الدمج
collab-team-not-awaiting-confirmation = هذه العملية لا تنتظر التأكيد
collab-team-action-limit = بلغت الإجراءات الحد
collab-team-token-limit = بلغت الرموز الحد
collab-team-member-timeout = بلغ العضو حد الوقت
collab-team-deadline = بلغ الفريق حد الوقت
collab-team-handoff-limit = بلغت التسليمات الحد
collab-team-pair-limit = بلغ الذهاب والإياب الحد
collab-team-stopped = توقف التشغيل
collab-team-agent-blocked = تعطل العضو
collab-team-agent-error = واجه العضو خطأً
collab-team-agent-failed = لم يكمل العضو المهمة
collab-team-handoff-invalid = التسليم غير صالح
collab-team-route-invalid = التسليم لا يتبع علاقات الفريق
collab-team-review-required = تتطلب التغييرات مراجعة
collab-team-interrupted = انقطع التشغيل فجأة
collab-team-git-error = فشلت عملية المستودع
collab-team-io-error = تعذرت قراءة أو كتابة بيانات الفريق
collab-team-store-error = فشل تخزين بيانات الفريق
collab-team-isolation-unverified = تعذر تأكيد عزل نسخة العمل؛ لم يبدأ العمل.
collab-team-round-changed = تغير مجلد الجولة بشكل غير متوقع
collab-team-session-mismatch = تعذر على العضو متابعة عمله السابق.
collab-team-state-invalid = حالة التشغيل لا تسمح بهذا الإجراء
collab-team-redacted = المحتوى مخفي
collab-team-server = تعذر على خدمة الفريق إكمال الإجراء

# Team editing feedback
collab-run-label = تشغيل
collab-require-review = المراجعة إلزامية بعد العمل
collab-saved = تم حفظ الفريق

# Team timeline
collab-selected-run = التشغيل المحدد
collab-seconds = ثوانٍ
collab-actions = الإجراءات

# Team rounds
collab-round = جولة

# Team file export
collab-save-before-export = احفظ الفريق قبل تصديره.

# Template member names
collab-name-lead = المخطط
collab-name-implement = المنفذ
collab-name-review = المراجع
collab-name-second = المنفذ الثاني

# Team returned work
collab-returned = أُعيد العمل إلى عضو

collab-merge-accept = تأكيد الدمج

collab-project-storage = تُحفظ الفرق حسب المشروع في بيانات التطبيق الخاصة، لا في المستودع.

collab-issue-member-id = العضو مكرر أو غير معروف؛ أضفه مجددًا.

collab-issue-version = إعداد الفريق من إصدار غير مدعوم.

collab-issue-worktree = يجب العمل في نسخة معزولة.

collab-issue-confirmation = يجب أن يؤكد المستخدم قبل الدمج.

collab-issue-file = تعذرت قراءة ملف إعداد الفريق.

collab-issue-field = محتوى هذا الحقل أو تنسيقه غير صحيح.

collab-send-title = إرسال إلى الفريق؟

collab-send-confirm = تأكيد وبدء العمل

collab-send-members = أعضاء الفريق لهذه المهمة

collab-send-brief = معاينة الموجز

collab-send-branch = يعمل الفريق في فرع منفصل. لن يتغير فرعك إلا بعد تأكيد الدمج.

collab-send-cost = سيستهلك هذا التشغيل من رصيدك لدى الوكلاء.

collab-send-changed = تغير المشروع أو الفريق. راجعه وأكد مجددًا.

collab-round-task = مهمة الجولة

collab-round-handoff = إلى من سُلّم العمل ولماذا

collab-round-result = نتيجة الجولة

collab-round-title = الجولة { $number } · { $name } ({ $agent })
collab-team-config-changed = تغير الفريق. راجعه وأكد مجددًا.
collab-round-return-task = تلخيص العمل وإعادة النتيجة
collab-discarded = تم تجاهل التشغيل
collab-discard = تجاهل…
collab-discard-confirm = هل تريد تجاهل هذا التشغيل؟
collab-discard-details = سيُحذف فرع المهمة ونسخ العمل الخاصة بهذا التشغيل، بما في ذلك التغييرات غير المثبتة فيها. سيُحتفظ بسجل التشغيل والأحداث والتصحيحات الخارجة عن النطاق.
collab-discard-accept = تجاهل التشغيل
collab-discard-dirty = احتوت نسخة العمل على تغييرات غير مثبتة عند حذفها.

# 收尾一：审图修正（界面）
flow-module-link = { $how } { $module }
flow-verb-receive = تستقبل
flow-verb-read = تقرأ
flow-verb-write = تكتب
flow-verb-configure = تهيّئ
flow-verb-use = تستخدم
flow-verb-interrupt = تستجيب لمقاطعة
section-summary = { $name }: { $summary }
section-collapse = طي
section-expand = توسيع
section-tip = { $summary } ({ $action })
section-tip-shortcut = { $summary } ({ $action }، ⁦Alt+{ $number }⁩)
decision-review-phase = مراجعة هذه المرحلة
review-method-manual = المراجعة يدويًا
legend-loop = حلقة
search-short = بحث
selection-ask-button = اسأل
unit-byte = بايت
unit-kb = كيلوبايت
unit-mb = ميغابايت
neighbour-none = لا شيء
neighbour-no-previous = لا توجد خطوة سابقة
neighbour-no-next = لا توجد خطوة تالية
model-effort-phrase = الجهد { $name }
delivery-note-delivered = سُلِّم
delivery-note-pending = لم يُسلَّم بعد
review-evidence-passed = ناجح
review-evidence-returned = أُعيد
tests-none = لا شيء
acceptance-none = لا شيء
redline-passed = ناجح
redline-expired = غير محدّث
test-expired = غير محدّث
phase-delivered-awaiting-review = سُلّمت، بانتظار المراجعة
redlines-all-passed = { $total ->
    [zero] لا شيء
    [one] ناجح
    [two] الاثنان ناجحان
    [few] الـ { $total } كلها ناجحة
    [many] الـ { $total } كلها ناجحة
   *[other] الـ { $total } كلها ناجحة
}
redlines-count-passed = نجح { $passed } من { $total }
changed-files-outside = { $files }، مع تغييرات خارج النطاق
role-name-frontend = الواجهة الأمامية
role-name-design = التصميم
pin-breakdown = تثبيت التفصيل التقني ليبقى مفتوحًا عند فتح تبويبات أخرى
pane-toggle-name = اللوحة الجانبية: الخصائص والمحادثة
pane-toggle-tip = اللوحة الجانبية: الخصائص والمحادثة (Ctrl+I)
redline-failed = فشل
redline-unverified = لم يُتحقَّق منه
decision-start-phase = يمكنك بدء هذه المرحلة

first-map-context-startup = تهيئة
first-map-step-startup = يستدعيها { $macro } عند بدء التشغيل
first-map-step-registered = تُسجَّل عبر { $member } لاستدعائها من الخارج
first-map-step-assigned = تُسنَد إلى الحقل { $field } في الدالة { $owner }
first-map-step-armed = تُضبط بواسطة { $macro } داخل { $owner }
first-map-step-armed-top = تُضبط بواسطة { $macro } على مستوى الملف
first-map-step-armed-by = تُضبط بواسطة { $macro }
first-map-step-armed-unnamed = تُسجَّل بوصفها دالة رد نداء

first-map-step-handed-via = تتلقى التحكم من { $owner } عبر { $via }
first-map-step-handed-argument = تُمرَّر وسيطًا إلى { $via } داخل { $owner }
first-map-step-handed-value = تُمرَّر كمؤشر دالة في { $owner }
drill-hands-to = تسلّم التحكم إلى
drill-handed-from = تتلقى التحكم من
first-map-step-exported = تُصدَّر عبر { $macro }. لم يُعثر على دالة تستدعيها داخل المشروع

drill-no-direct-caller = لا توجد دالة تستدعيها مباشرةً
drill-no-direct-callee = لا تستدعي دالة هنا مباشرةً
drill-handoff-via = عبر { $via }
drill-handoff-guess = هدف محتمل بحسب النوع
drill-handoff-lines = تشير الخطوط المتقطعة إلى انتقال التحكم
drill-handoff-counts = تتلقى التحكم من { $from ->
    [zero] { $from } دوال
    [one] دالة واحدة
    [two] دالتين
    [few] { $from } دوال
    [many] { $from } دالة
   *[other] { $from } دالة
} · تسلّم التحكم إلى { $to ->
    [zero] { $to } دوال
    [one] دالة واحدة
    [two] دالتين
    [few] { $to } دوال
    [many] { $to } دالة
   *[other] { $to } دالة
}
drill-handoff-pointer = مؤشر دالة
drill-direct-lines = تشير الخطوط المتصلة إلى الاستدعاءات
drill-by-type = بحسب النوع
drill-type-lines = تشير الخطوط المنقّطة إلى انتقال محتمل للتحكم بحسب النوع
drill-unreviewed-links = علاقات مستنتجة من الكود ولم يراجعها أحد بعد
drill-brief-function = الدالة

signals-title = تشخيص
signals-input = ألصق تتبعًا أو رابطًا أو نصًا أو مفتاح حالة
signals-help = اتركه فارغًا لرؤية المخاطر. أدخل عدد الإيداعات بدلًا من آخر ٧ أيام. التحليل محلي. أزل البيانات الخاصة.
signals-week = آخر ٧ أيام
signals-window = من ١ إلى ٥٠٠ إيداع دون الدمج
signals-find = بحث
signals-focus = تحليل المحدد
signals-clear = مسح الطبقة
signals-pin = عرض على الخريطة
signals-noise = إطارات خارجية
signals-count = ملفات { $files } · مواقع { $nodes } · إطارات خارجية مستبعدة { $noise }
signals-legend = الأحمر لتسلسل المكدس والأخضر لتغييرات الملف والأصفر للسهو المحتمل والبنفسجي للمخاطر. الروابط المتقطعة تقديرية.
signals-nogit = سجل Git غير متاح.
signals-history = إيداعات مفحوصة { $count }. تغييرات جماعية مستبعدة { $bulk }.
signals-limited = النتائج جزئية. راجع المصدر.
signals-missing = سهو محتمل · تغيّر ← راجع
signals-empty = لا نتائج. جرّب مسارًا نسبيًا ورقم السطر أو نصًا أقصر.
signals-state = الحالة المشتركة · الكتابة والقراءة
signals-read = قراءة
signals-write = كتابة
signals-recent = إيداعات الملف الأخيرة
signals-emptycatch = معالج استثناء فارغ
signals-resource = عمليات الحجز أكثر من التحرير. راجع الملكية.
signals-earlyexit = قد يتجاوز الخروج المبكر تحرير الموارد
signals-untested = لا مرجع اختبار ظاهر · المستدعون
signals-candidate = تطابق الاسم
signals-frame = الإطار التالي
signals-shared = حالة مشتركة
signals-emit = إرسال حدث
signals-on = استقبال حدث
signals-publish = نشر
signals-subscribe = اشتراك
signals-api = مسار واجهة البرمجة
signals-request = طلب
signals-page = صفحة
signals-event = حدث
signals-topic = موضوع الرسالة
signals-env = متغير بيئة
signals-message = رسالة بين العمليات
signals-probe = اختبار معزول · حدد الدوال أدناه أولًا
signals-watch = تسجيل المدخلات والمخرجات
signals-program = المسار المطلق لمشغل Python أو Node.js
signals-entry = مسار البرنامج نسبةً إلى المستودع
signals-consent = استخدم برامج موثوقة في مستودع نظيف. تشغيل معزول حتى ٣٠ ثانية. قد تتضمن القيم بيانات خاصة. تُحذف النسخة تلقائيًا.
signals-required = حدد من ١ إلى ١٦ دالة وأدخل المسارين.
signals-run = تأكيد وتشغيل معزول
signals-success = نجح التشغيل وحُذفت النسخة · العينات
signals-failed = فشل التشغيل وحُذفت النسخة · العينات
signals-missed = لم يتم رصد إرجاع أو استثناء

boundary-title = اختبارات القيم الحدية
boundary-select = اضغط على Shift واسحب لتحديد الدوال المراد اختبارها
boundary-help = حدّد من دالة واحدة إلى 16 لاختبار الأعداد السالبة والصفر والقيم الخالية المسموحة وحدود الأنواع دون كتابة برنامج خاص.
boundary-summary = الإجمالي · نجح { $passed } · فشل { $failed } · للمراجعة { $review } · لم يُنفّذ { $blocked }
boundary-cleaned = أُزيلت النسخ المؤقتة
boundary-generator-local = توليد محلي
boundary-generator-empty = لم يضف الوكيل حالات جديدة. استُخدمت القواعد المحلية.
boundary-generator-fallback = الوكيل غير متاح أو الردّ غير صالح. استُخدمت القواعد المحلية.
boundary-generator-agent = حالات أو نتائج متوقعة يقترحها الوكيل
boundary-input = المدخلات
boundary-expected = المتوقع
boundary-actual = الفعلي
boundary-failed = فشل
boundary-passed = نجح
boundary-review = للمراجعة
boundary-blocked = لم يُنفّذ
boundary-negative = سالب
boundary-zero = صفر
boundary-null = قيمة خالية
boundary-minimum = الحد الأدنى
boundary-maximum = الحد الأقصى
boundary-cases = حالات أخرى
boundary-unsupported = يدعم دوال الوحدات في Python وNode.js ودوال الأعداد الصحيحة البسيطة في C/C++ وRust وتحويلات IIO. تُتخطى التواقيع غير المدعومة والأسماء المكررة أو الحساسة.
boundary-git = حلّل أولًا مشروع Git يحتوي على إيداع واحد على الأقل.
boundary-skipped = لا توجد دوال قابلة للاختبار
boundary-compare = اختبر الإيداع الأب أيضًا لمقارنة السلوك
boundary-agent = اطلب من الوكيل اقتراح حالات ونتائج متوقعة
boundary-provider = تُشارك شفرة المشروع مع النموذج المحدّد وقد يُستهلك رصيد. أزل علامة الاختيار للتوليد المحلي.
boundary-local = لم يُحدّد نموذج محادثة. تُستخدم القواعد المحلية.
boundary-runtime = المفسّرات والمترجمات · اكتشاف تلقائي أو اختيار يدوي
boundary-consent = استخدم مستودعًا موثوقًا بلا تغييرات. مهلة كل عملية بناء أو تشغيل 30 ثانية. قد تحتوي النتائج على بيانات خاصة.
boundary-count = حدّد من دالة واحدة إلى 16 دالة.
boundary-running = جارٍ إنشاء الاختبارات وتشغيلها ثم التنظيف تلقائيًا…
boundary-run = إنشاء الاختبارات وتشغيلها
boundary-basis-previous = الإيداع الأب
boundary-basis-agent = توقّع الوكيل، يحتاج إلى مراجعة
boundary-basis-type = نوع النتيجة المُعلن
boundary-basis-test = شرط في اختبار موجود
boundary-basis-unknown = لا توجد نتيجة متوقعة مستقلة. سُجّلت النتيجة الفعلية فقط.
boundary-error-runtime = تعذّر العثور على المفسّر. اختره يدويًا.
boundary-error-load = تعذّر تحميل الدالة أو الوحدة. تحقّق من التبعيات.
boundary-error-timeout = انتهت مهلة الاستدعاء
boundary-error-output = النتيجة مفقودة أو غير صالحة
boundary-extra = حالة اقترحها الوكيل
boundary-skip-count = دوال جرى تخطّيها { $count }
boundary-native = يُستخدم Clang مع C/C++ وrustc مع Rust لاختبار الإشارات والفيض والقسمة على صفر. تُختبر تحويلات IIO دون الاتصال بالأجهزة.
boundary-tools = اختر python أو node أو clang أو clang++ أو rustc.
boundary-basis-checked = اختبار حدود. تحقّق من قيود المدخلات.
boundary-basis-iio = قواعد تحويل IIO · حساب مستقل بأعداد صحيحة
boundary-guarded = معالجة المدخلات دون استثناء غير معالج أو خطأ حسابي
boundary-positive = موجب
boundary-minneg = الحد الأدنى مع −1
boundary-product = الحد الأقصى مع 2
boundary-fixed = مقياس الفاصلة الثابتة
boundary-sign = انقلاب الإشارة
boundary-divzero = القسمة على صفر
boundary-overflow = فيض عدد صحيح
boundary-conversion = التفاف أو تحويل عدد صحيح، يحتاج لمراجعة
boundary-shift = إزاحة غير صالحة
boundary-nullaccess = فك إشارة مؤشر فارغ
boundary-panic = استثناء غير معالج
boundary-error-clang = تعذّر العثور على Clang. اختر clang.
boundary-error-rustc = تعذّر العثور على مترجم Rust. اختر rustc.
boundary-error-compile = فشل البناء. تحقّق من التبعيات والترويسات وإصدار المترجم.
boundary-error-link = فشل الربط. تحقّق من Windows SDK وبيئة C وأداة الربط.
boundary-error-process = توقفت عملية الاختبار بشكل غير متوقع
boundary-signs = تركيبات الإشارات
boundary-guard-count = عدد حالات فشل اختبارات الحماية { $count }. تحقّق من المدخلات المسموحة.

## Command line on macOS and Linux
paths-not-absolute = يجب أن يكون { $name } مسارًا مطلقًا (يبدأ بـ /).
paths-no-home = تعذّر العثور على المجلد الرئيسي. عيّن HOME، أو عيّن COEVON_HOME إلى المجلد الذي يحفظ فيه Coevon ملفاته.
paths-cannot-create = تعذّر إنشاء المجلد { $path }: { $error }
cbm-no-build = لا يتوفر لدى Coevon قارئ كود لهذه المنصة ({ $platform })، لذا لا يمكنه قراءة الكود هنا. المنصات المدعومة: macOS (arm64 وx86_64) وLinux (x86_64 وarm64) وWindows (x64).
cbm-missing = لم يُعثر على قارئ الكود (CBM { $platform } 0.9.0)؛ مكانه: { $path }. عيّن COEVON_CBM إلى مسار القارئ، أو أعد تشغيل أمر التثبيت: { $install }
cbm-not-executable = لا يمكن تشغيل قارئ الكود { $path } (CBM { $platform } 0.9.0) لأنه بلا إذن تنفيذ. امنحه إذن التنفيذ بالأمر chmod +x، أو أعد تشغيل أمر التثبيت: { $install }
cbm-unverified = الملف { $path } ليس قارئ الكود المعتمد في Coevon (CBM { $platform } 0.9.0)، لذا لم يُشغَّل حفاظًا على الأمان. إذا كان المتغير COEVON_CBM أو ARCHMAP_CBM مضبوطًا، فاحذفه أو اجعله يشير إلى القارئ المعتمد؛ وإلا فأعد تشغيل أمر التثبيت: { $install }
open-no-browser = تعذّر فتح متصفح. افتح صفحة الخريطة في متصفح: { $path }

## Shared page (the offline map build --html writes)
viewer-app-name = خريطة البنية
viewer-title = { $project } — خريطة البنية
viewer-search-placeholder = ابحث في الخطوات والواجهات والملفات والدوال
viewer-search-source-placeholder = ابحث عن أسماء الملفات أو مسارات المجلدات
viewer-search = بحث
viewer-keys = اختصارات لوحة المفاتيح
viewer-pane-toggle = إظهار لوحة الخصائص أو إخفاؤها
viewer-pane = لوحة الخصائص
viewer-views = طرق العرض
viewer-commands = الأوامر
viewer-source = مجلدات المصدر
viewer-functions = الدوال
viewer-close = إغلاق
viewer-splitter = تغيير عرض لوحة الخصائص
viewer-properties = الخصائص
viewer-pane-close = إغلاق لوحة الخصائص
viewer-zoom-out = تصغير
viewer-zoom = التكبير
viewer-zoom-in = تكبير
viewer-canvas-label = لوحة الخريطة: اسحب للتحريك، وCtrl+العجلة للتكبير
viewer-copy-blocked = لم يسمح المتصفح بالنسخ. النص الكامل في لوحة المعاينة؛ انسخه من هناك.
viewer-nav-toggle = توسيع شريط التنقل أو طيّه
viewer-flow-sub = { $counts }، بترتيب التنفيذ
viewer-graph-sub = كل الروابط بين الأقسام والخطوات والواجهات
viewer-no-modules-yet = لم تُستورد أي واجهات بعد
viewer-changes-sub-list = في قائمة التغييرات { $count ->
    [zero] لا بنود
    [one] بند واحد
    [two] بندان
    [few] { $count } بنود
    [many] { $count } بندًا
   *[other] { $count } بند
}
viewer-changes-sub-history = { $count ->
    [zero] لا تغييرات حديثة
    [one] تغيير حديث واحد
    [two] تغييران حديثان
    [few] { $count } تغييرات حديثة
    [many] { $count } تغييرًا حديثًا
   *[other] { $count } تغيير حديث
}
viewer-n-stages = { $count ->
    [zero] { $count } أقسام
    [one] قسم واحد
    [two] قسمان
    [few] { $count } أقسام
    [many] { $count } قسمًا
   *[other] { $count } قسم
}
viewer-n-steps = { $count ->
    [zero] { $count } خطوات
    [one] خطوة واحدة
    [two] خطوتان
    [few] { $count } خطوات
    [many] { $count } خطوةً
   *[other] { $count } خطوة
}
viewer-n-modules = { $count ->
    [zero] { $count } واجهات
    [one] واجهة واحدة
    [two] واجهتان
    [few] { $count } واجهات
    [many] { $count } واجهةً
   *[other] { $count } واجهة
}
viewer-n-mods = { $count ->
    [zero] { $count } وحدات
    [one] وحدة واحدة
    [two] وحدتان
    [few] { $count } وحدات
    [many] { $count } وحدةً
   *[other] { $count } وحدة
}
viewer-n-interfaces = { $count ->
    [zero] { $count } واجهات
    [one] واجهة واحدة
    [two] واجهتان
    [few] { $count } واجهات
    [many] { $count } واجهةً
   *[other] { $count } واجهة
}
viewer-n-interfaces-short = { $count ->
    [zero] { $count } واجهات
    [one] واجهة واحدة
    [two] واجهتان
    [few] { $count } واجهات
    [many] { $count } واجهةً
   *[other] { $count } واجهة
}
viewer-n-files = { $count ->
    [zero] { $count } ملفات
    [one] ملف واحد
    [two] ملفان
    [few] { $count } ملفات
    [many] { $count } ملفًا
   *[other] { $count } ملف
}
viewer-n-dirs = { $count ->
    [zero] { $count } مجلدات
    [one] مجلد واحد
    [two] مجلدان
    [few] { $count } مجلدات
    [many] { $count } مجلدًا
   *[other] { $count } مجلد
}
viewer-n-items = { $count ->
    [zero] { $count } عناصر
    [one] عنصر واحد
    [two] عنصران
    [few] { $count } عناصر
    [many] { $count } عنصرًا
   *[other] { $count } عنصر
}
viewer-n-functions = { $count ->
    [zero] { $count } دوال
    [one] دالة واحدة
    [two] دالتان
    [few] { $count } دوال
    [many] { $count } دالةً
   *[other] { $count } دالة
}
viewer-functions-found = { $count ->
    [zero] { $count } دوال
    [one] دالة واحدة
    [two] دالتان
    [few] { $count } دوال
    [many] { $count } دالةً
   *[other] { $count } دالة
}
viewer-n-hops = { $count ->
    [zero] { $count } قفزات
    [one] قفزة واحدة
    [two] قفزتان
    [few] { $count } قفزات
    [many] { $count } قفزةً
   *[other] { $count } قفزة
}
viewer-n-pins = { $count ->
    [zero] { $count } أطراف
    [one] طرف واحد
    [two] طرفان
    [few] { $count } أطراف
    [many] { $count } طرفًا
   *[other] { $count } طرف
}
viewer-n-selected = { $count ->
    [zero] لم يُحدَّد شيء
    [one] عنصر واحد محدد
    [two] عنصران محددان
    [few] { $count } عناصر محددة
    [many] { $count } عنصرًا محددًا
   *[other] { $count } عنصر محدد
}
viewer-selected = المحدد: { $label } ({ $count ->
    [zero] { $count } عناصر
    [one] عنصر واحد
    [two] عنصران
    [few] { $count } عناصر
    [many] { $count } عنصرًا
   *[other] { $count } عنصر
})
viewer-nothing-selected = لا شيء محدد
viewer-not-tracing = لا تتبّع
viewer-downstream-n = باتجاه المصب: { $count ->
    [zero] لا مواضع
    [one] موضع واحد
    [two] موضعان
    [few] { $count } مواضع
    [many] { $count } موضعًا
   *[other] { $count } موضع
}
viewer-upstream-n = باتجاه المنبع: { $count ->
    [zero] لا مواضع
    [one] موضع واحد
    [two] موضعان
    [few] { $count } مواضع
    [many] { $count } موضعًا
   *[other] { $count } موضع
}
viewer-code-version = الكود { $version }
viewer-back-to-overview = العودة إلى نظرة المصدر العامة
viewer-source-root = جذر المصدر
viewer-open-flow = فتح التدفق
viewer-downstream = باتجاه المصب
viewer-downstream-tip = تتبّع باتجاه المصب: ما الذي يتأثر بتغيير هنا
viewer-upstream = باتجاه المنبع
viewer-upstream-tip = تتبّع باتجاه المنبع: من أين تأتي بياناته وشروطه
viewer-clear = مسح
viewer-clear-tip = مسح التحديد والتتبّع والبحث
viewer-hide-overview = إخفاء النظرة العامة
viewer-show-overview = إظهار النظرة العامة
viewer-fit = ملاءمة النافذة
viewer-collapse-stages = طيّ حسب القسم
viewer-interface-modules = الواجهات
viewer-all-edges = كل الروابط
viewer-all-edges-tip = تظهر الروابط بين الخطوات والواجهات باهتة عادةً
viewer-copy-all = نسخ الكل ({ $count })
viewer-copy-all-tip = نسخ قائمة التغييرات كاملة لوكيلك
viewer-clear-list = إفراغ القائمة
viewer-add-to-list = إضافة إلى القائمة
viewer-add-to-list-tip = ضع التحديد والتغيير الذي كتبته في قائمة التغييرات
viewer-copy-order = نسخ طلب التغيير
viewer-main-path = المسار الرئيسي: { $path }
viewer-hands-over = ، يسلّم { $what }
viewer-semi = ؛{" "}
viewer-colon = :{" "}
viewer-paren = ({ $text })
viewer-jump-to = الانتقال إلى { $name }
viewer-main-path-overview = نظرة عامة على المسار الرئيسي
viewer-main-path-legend = كل شريط خطّ تنفيذ؛ وتحمل الأسهم ما يُسلَّم؛ والخطوط الحمراء المتقطعة حلقات
viewer-select-stage = القسم كله
viewer-select-stage-tip = تحديد كل خطوات هذا القسم
viewer-open-stage-functions = عرض دوال هذا القسم
viewer-uses-modules = الواجهات التي يستخدمها: { $names }
viewer-exit = المخرج: { $exit }
viewer-side-and-base = المسارات الجانبية والأساس
viewer-group-other = أخرى
viewer-no-steps = لا خطوات في الخريطة بعد.
viewer-graph-label = الخريطة: { $counts }
viewer-stage-steps = { $steps }: { $titles }
viewer-name-kind = { $name } ({ $kind })
viewer-no-modules-title = لا واجهات بعد
viewer-no-modules-how = اطلب من وكيلك تشغيل { $command } لاستيرادها من CubeMX أو بيان إضافة أو ملحق أو package.json ونحوها، أو اكتبها يدويًا مما يجده { $scan }.
viewer-import-target = مجلد المشروع أو ملف الإعداد
viewer-irq = المقاطعة { $priorities }
viewer-used-in-steps = تُستخدم في { $count ->
    [zero] { $count } خطوات
    [one] خطوة واحدة
    [two] خطوتين
    [few] { $count } خطوات
    [many] { $count } خطوةً
   *[other] { $count } خطوة
}
viewer-not-linked = غير مرتبطة بأي خطوة
viewer-pin-table = كل الأطراف
viewer-col-pin = الطرف
viewer-col-signal = الإشارة
viewer-col-label = التسمية
viewer-col-module = الوحدة
viewer-col-mode = الوضع
viewer-sort-hint = انقر عنوان عمود للفرز
viewer-change-list = قائمة التغييرات
viewer-list-empty = القائمة فارغة
viewer-list-empty-how = اختر موضعًا في التدفق أو الخريطة أو الواجهات، واكتب كيف تغيّره، ثم اختر «إضافة إلى القائمة».
viewer-list-empty-how-2 = حين تجمع عدة بنود، انسخها كلها هنا لوكيلك.
viewer-item-note = ملاحظة البند { $n }
viewer-goals = الأهداف: { $goals }
viewer-move-up = نقل لأعلى
viewer-move-down = نقل لأسفل
viewer-remove = إزالة
viewer-remove-tip = إزالة هذا البند
viewer-copy-whole-list = نسخ القائمة كاملة ({ $count ->
    [zero] لا بنود
    [one] بند واحد
    [two] بندان
    [few] { $count } بنود
    [many] { $count } بندًا
   *[other] { $count } بند
})
viewer-recent-changes = التغييرات الأخيرة
viewer-history-empty = بعد أن يغيّر وكيلك الكود يشغّل coevon record، فيظهر السجل هنا وتُعلَّم الخطوات التي مسّها بـ«تغيّرت» على الخريطة.
viewer-recent-mark = تغيّرت
viewer-folder-path = مسار المجلد الحالي
viewer-prev-page = الصفحة السابقة
viewer-next-page = الصفحة التالية
viewer-source-no-match = لا ملف ولا مجلد مطابق.
viewer-search-results = نتائج البحث
viewer-root-files = ملفات الجذر
viewer-browse-by-map = تصفّح حسب مجموعات الخريطة
viewer-file-distribution = توزيع الملفات
viewer-treemap-hint = المساحة تمثل عدد الملفات بما فيها المجلدات الفرعية · انقر كتلة لفتح مجلدها
viewer-files-here = الملفات هنا
viewer-treemap-label = مخطط شجري لعدد الملفات في كل مجلد
viewer-open-submap = فتح خريطة نظام فرعي
viewer-file-path = مسار الملف
viewer-relative-path = المسار النسبي
viewer-copy-relative-path = نسخ المسار النسبي
viewer-copied-relative-path = نُسخ المسار النسبي
viewer-copy-path-blocked = لم يسمح المتصفح بالنسخ؛ حدّد مسار الملف وانسخه بنفسك.
viewer-back-to-folder = العودة إلى مجلده
viewer-up-one-level = مستوى واحد لأعلى
viewer-top-folders = المجلدات العليا
viewer-subfolders = المجلدات الفرعية
viewer-files = الملفات
viewer-pick-something = اختر خطوة أو واجهة
viewer-pick-how = Shift يحدد سلسلة من الخطوات، وCtrl يضيفها واحدة تلو الأخرى.
viewer-pick-how-2 = انقر بزر الفأرة الأيمن للتتبّع أو النسخ أو الإضافة إلى القائمة.
viewer-interface-module = واجهة
viewer-remove-id = إزالة { $id }
viewer-remove-from-selection = إزالة من التحديد
viewer-prop-code = الكود
viewer-prop-state = الحالة
viewer-prop-timing = التوقيت
viewer-prop-settings = الإعدادات
viewer-prop-records = السجلات
viewer-auto-found = عُثر عليها تلقائيًا: { $at }
viewer-written-in-map = مكتوب في الخريطة
viewer-prop-config = الإعداد
viewer-prop-irq = المقاطعات
viewer-irq-priority = الأسبقية { $priority }
viewer-irq-sub = الفرعية { $sub }
viewer-prop-via = عبر
viewer-prop-used-by = تستخدمها
viewer-prop-match = الأسماء التي تُعرف بها
viewer-prev-step = الخطوة السابقة
viewer-before-this = قبل هذا الجزء
viewer-next-step = الخطوة التالية
viewer-after-this = بعد هذا الجزء
viewer-reach = النطاق المتأثر
viewer-reach-sub = متتبَّع عبر البيانات وتدفق التحكم
viewer-how-to-change = كيف تغيّره
viewer-goals-label = الأهداف
viewer-note-placeholder = ما الخطأ الآن وما الذي يجب أن يصبح عليه (يمكنك تركه فارغًا وإكماله بعد النسخ)
viewer-change-order = طلب التغيير
viewer-goals-pick = الأهداف (يمكن اختيار عدة)
viewer-note = ملاحظة
viewer-copy-order-tip = نسخه لوكيلك
viewer-add-to-list-later = اجمع عدة بنود وسلّمها معًا
viewer-preview = معاينة
viewer-copied-order = نُسخ طلب التغيير؛ الصقه لوكيلك.
viewer-added-to-list = أُضيف إلى قائمة التغييرات ({ $count ->
    [zero] لا بنود
    [one] بند واحد
    [two] بندان
    [few] { $count } بنود
    [many] { $count } بندًا
   *[other] { $count } بند
}). انسخها كلها من التغييرات.
viewer-copied-list = نُسخت قائمة التغييرات كاملة ({ $count ->
    [zero] لا بنود
    [one] بند واحد
    [two] بندان
    [few] { $count } بنود
    [many] { $count } بندًا
   *[other] { $count } بند
}).
viewer-open-functions = عرض دوالها
viewer-trace-down = تتبّع باتجاه المصب
viewer-trace-up = تتبّع باتجاه المنبع
viewer-add-to-change-list = إضافة إلى قائمة التغييرات
viewer-copy-ids = نسخ المعرّفات
viewer-copied = نُسخ: { $text }
viewer-copy-code-locations = نسخ مواضع الكود
viewer-copied-code-locations = نُسخت مواضع الكود
viewer-copy-code-location = نسخ موضع الكود
viewer-copy-x = نسخ { $text }
viewer-show-in-flow = إظهار في التدفق
viewer-show-in-modules = إظهار في الواجهات
viewer-show-in-graph = إظهار على الخريطة
viewer-select-whole-stage = تحديد القسم كله
viewer-key-esc = مسح البحث والتتبّع والتحديد؛ إغلاق القوائم
viewer-key-move = التنقل بين الخطوات
viewer-key-range-keys = Shift+الأسهم / Shift+نقرة
viewer-key-range = تحديد سلسلة من الخطوات
viewer-key-add-keys = Ctrl+نقرة / Ctrl+مسافة
viewer-key-add = الإضافة واحدًا تلو الآخر
viewer-key-trace = تتبّع باتجاه المصب / المنبع
viewer-copy-whole-change-list = نسخ قائمة التغييرات كاملة
viewer-key-f6 = التنقل بين شريط التنقل والمحتوى ولوحة الخصائص
viewer-key-menu-keys = Shift+F10 / مفتاح القائمة
viewer-key-menu = قائمة السياق
viewer-key-pan-keys = الخريطة: سحب / العجلة
viewer-key-pan = التحريك
viewer-key-zoom-keys = الخريطة: Ctrl+العجلة، + / -، 0
viewer-key-zoom = التكبير، ملاءمة النافذة
viewer-key-drill-in-keys = نقر مزدوج على خطوة
viewer-key-drill-in = عرض دوال الخطوة
viewer-key-drill-up = الصعود مستوى واحدًا في عرض الدوال
viewer-drill-inferred = مستنتج من الكود
viewer-drill-near = دوال كثيرة: تحمل هذه الصفحة دوال الخريطة وأقرب مستدعيها وما تستدعيه فقط
viewer-drill-path = موقعك في عرض الدوال
viewer-crumb-map = الخريطة
viewer-back = مستوى أعلى
viewer-copy-location = نسخ الموضع
viewer-called-from-n = { $count ->
    [zero] لا يستدعيها شيء
    [one] تُستدعى من موضع واحد
    [two] تُستدعى من موضعين
    [few] تُستدعى من { $count } مواضع
    [many] تُستدعى من { $count } موضعًا
   *[other] تُستدعى من { $count } موضع
}
viewer-calls-n = { $count ->
    [zero] لا تستدعي أي دالة
    [one] تستدعي دالة واحدة
    [two] تستدعي دالتين
    [few] تستدعي { $count } دوال
    [many] تستدعي { $count } دالةً
   *[other] تستدعي { $count } دالة
}
viewer-shared-helpers = { $count ->
    [zero] لا دوال مساعدة مشتركة
    [one] دالة مساعدة مشتركة واحدة
    [two] دالتان مساعدتان مشتركتان
    [few] { $count } دوال مساعدة مشتركة
    [many] { $count } دالةً مساعدة مشتركة
   *[other] { $count } دالة مساعدة مشتركة
}: تُستدعى من مواضع كثيرة فطُويت
viewer-show-more = إظهار { $count } أخرى
viewer-not-in-page = { $count ->
    [zero] لا شيء آخر خارج هذه الصفحة
    [one] واحدة أخرى ليست في هذه الصفحة
    [two] اثنتان أخريان ليستا في هذه الصفحة
    [few] { $count } أخرى ليست في هذه الصفحة
    [many] { $count } أخرى ليست في هذه الصفحة
   *[other] { $count } أخرى ليست في هذه الصفحة
}
viewer-more-not-drawn = { $count } أخرى لم تُرسم.
viewer-stage-more = في هذا القسم { $count ->
    [zero] لا دوال أخرى
    [one] دالة أخرى لم تُرسم
    [two] دالتان أخريان لم تُرسما
    [few] { $count } دوال أخرى لم تُرسم
    [many] { $count } دالةً أخرى لم تُرسم
   *[other] { $count } دالة أخرى لم تُرسم
}؛ ادخل إحدى خطواته لترى كل دوالها.
viewer-step-no-functions = لا موضع كود لهذه الخطوة على مستوى الدالة.
viewer-whole-file = الملف كاملًا
viewer-whole-file-n = الملف كاملًا · { $count ->
    [zero] { $count } دوال
    [one] دالة واحدة
    [two] دالتان
    [few] { $count } دوال
    [many] { $count } دالةً
   *[other] { $count } دالة
}
viewer-file-more = في هذا الملف { $count ->
    [zero] لا دوال أخرى
    [one] دالة أخرى لم تُرسم
    [two] دالتان أخريان لم تُرسما
    [few] { $count } دوال أخرى لم تُرسم
    [many] { $count } دالةً أخرى لم تُرسم
   *[other] { $count } دالة أخرى لم تُرسم
}؛ يمكنك الوصول إليها من الدوال التي تستدعيها.
viewer-function-gone = لا يوجد هذا الموضع في هذه الصفحة؛ ربما تغيّر الكود.
viewer-belongs-to = خطواتها
viewer-copy-fn-order-tip = نسخ طلب تغيير لهذه الدالة للصقه لوكيلك
viewer-lines-note = الخطوط استدعاءات مستنتجة من الكود؛ لم يراجعها أحد.
viewer-open-step-functions = عرض دوال هذه الخطوة
viewer-first-n = تظهر أول { $count }
viewer-drill-landing = اختر قسمًا أو خطوة لترى دوالها
viewer-drill-landing-hint = يمكنك أيضًا النقر نقرًا مزدوجًا على خطوة في التدفق، أو كتابة اسم دالة في مربع البحث.

## Command line: MCP in any project, connecting agents
mcp-open-a-project = لا يجد Coevon مشروعًا ليعرضه: { $folder } هو مجلدك الرئيسي أو جذر قرص، ولا يرسمه Coevon. افتح الوكيل في مجلد مشروع، أو أضف ‎--repo ومجلد المشروع إلى coevon mcp في إعدادات MCP الخاصة به.
mcp-folder-missing = مجلد المشروع المطلوب غير موجود: { $folder }
mcp-task-elsewhere = يعمل هذا الوكيل على مهمة ولا يمكنه الاطلاع إلا على الـ worktree الخاص بها، لكن ‎--repo يشير إلى { $folder }.
mcp-draft-note = رُسمت هذه الخريطة للتو من الكود. وهي غير محفوظة، ولا يمكن في هذه الجلسة إلا الاطلاع عليها. شغّل coevon map في المشروع لحفظها وفتحها في المتصفح.
mcp-draft-tools = (لا توجد خريطة لهذا المشروع بعد: يرسم أول استدعاء خريطةً من الكود، ويستغرق ذلك من بضع ثوانٍ إلى دقيقة؛ ولا يمكن في هذه الجلسة إلا الاطلاع عليها.)
mcp-draft-read-only = لا توجد خريطة محفوظة لهذا المشروع، لذا لا يمكن في هذه الجلسة إلا الاطلاع: لا تسجيل ولا أسئلة ولا مقترحات. شغّل coevon map في المشروع لحفظ الخريطة، ثم أعد توصيل Coevon.
mcp-draft-no-place = لا يوجد مكان لحفظ الخريطة المرسومة من الكود: { $problem }
mcp-config-scope-unsupported = لا يُدعَم حاليًا إلا ‎--scope user (إعداداتك على مستوى المستخدم)، وليس { $scope }.
mcp-config-no-program = لا يعرف Coevon مكان برنامجه، لذا لا يمكنه وضعه في الإعدادات.
mcp-config-not-utf8 = يحتوي مسار برنامج coevon، وهو { $path }، على أحرف لا تقبلها ملفات الإعدادات.
mcp-config-plan-set = سيُوصَل Coevon بهؤلاء الوكلاء:
mcp-config-plan-remove = سيُزال Coevon من هؤلاء الوكلاء:
mcp-config-missing = غير موجود على هذا الحاسوب؛ تم تخطّيه
mcp-config-same = موصول بالفعل؛ لا شيء يتغيّر
mcp-config-nothing-to-remove = لا يوجد إدخال coevon؛ لا شيء يُزال
mcp-config-file = الملف: { $path }
mcp-config-runs = يشغّل: { $command }
mcp-config-manual = لا يستطيع Coevon تشغيل أوامره نيابةً عنك. شغّلها في الطرفية:
mcp-config-now = الآن: { $entry }
mcp-config-now-none = الآن: لا يوجد إدخال coevon
mcp-config-now-unknown = الآن: تعذّرت قراءة إعداداته
mcp-config-becomes = يصبح: { $entry }
mcp-config-becomes-none = يصبح: بلا إدخال coevon
mcp-config-codex-no-folder = مجلد إعدادات Codex، وهو { $path }، غير موجود بعد. شغّل Codex مرة واحدة، ثم شغّل coevon mcp-config مجددًا.
mcp-config-not-json = الملف { $path } ليس JSON صارمًا (ربما يحتوي على تعليقات)، لذا يتركه Coevon كما هو. أضف إدخال coevon إلى mcpServers بنفسك.
mcp-config-not-object = الملف { $path } لا يشبه إعدادات Cursor (يجب أن يكون المستوى الأعلى وmcpServers كائنَي JSON)، لذا يتركه Coevon كما هو.
mcp-config-not-toml = الملف { $path } ليس TOML يستطيع Coevon قراءته (أو أن mcp_servers فيه ليس جدولًا)، لذا يتركه Coevon كما هو. أصلحه أولًا، أو أضف قسم coevon بنفسك.
mcp-config-cannot-read = تعذّرت قراءة { $path }: { $problem }
mcp-config-cannot-write = تعذّرت الكتابة في { $path }: { $problem }
mcp-config-not-text = ليس ملفًا نصيًا
mcp-config-broken-link = { $path } رابط إلى ملف غير موجود، لذا يتركه Coevon كما هو.
mcp-config-ask = هل تُطبَّق هذه التغييرات؟ [Y/n]
mcp-config-nothing-changed = لم يتغيّر شيء.
mcp-config-not-terminal = لا توجد طرفية هنا للتأكيد، لذا لم يتغيّر شيء. لتطبيق التغييرات، شغّل الأمر مجددًا مع ‎--yes، أو أضف الإعدادات أعلاه بنفسك.
mcp-config-done = { $client }: تم التوصيل.
mcp-config-done-same = { $client }: موصول بالفعل؛ لم يتغيّر شيء.
mcp-config-removed = { $client }: أُزيل coevon.
mcp-config-removed-none = { $client }: لا يوجد إدخال coevon؛ لا شيء يُزال.
mcp-config-skipped = { $client }: غير موجود على هذا الحاسوب؛ تم تخطّيه.
mcp-config-do-yourself = { $client }: لا يستطيع Coevon تشغيل أوامره نيابةً عنك. شغّلها في الطرفية:
mcp-config-left = { $client }: { $why }
mcp-config-claude-failed = لم يقبل Claude Code الإعداد: { $problem }
mcp-config-backup = حُفظت نسخة احتياطية من الملف السابق في { $path }
mcp-config-restart = أعد تشغيل هؤلاء الوكلاء (أو ابدأ جلسة جديدة) لاستخدام Coevon في أي مشروع.
mcp-config-none-found = لم يُعثر على Claude Code ولا Codex ولا Cursor على هذا الحاسوب. شغّل coevon mcp-config --print وأضف ما يطبعه بنفسك.
mcp-config-some-failed = تعذّر تغيير إعدادات بعض الوكلاء؛ راجع ما سبق.
mcp-config-legacy-hint = أعلاه إعداد MCP لخريطة هذا المشروع. لتوصيل Claude Code وCodex وCursor بـ Coevon، شغّل: coevon mcp-config --client all

## Command line: pages that go down to functions
build-drill-unavailable = تعذّرت قراءة الدوال والاستدعاءات، لذا لا تنزل هذه الصفحة أبعد من الخطوات. { $problem }
build-drill-included = تحمل الصفحة { $count ->
    [zero] { $count } دوال
    [one] دالة واحدة
    [two] دالتين
    [few] { $count } دوال
    [many] { $count } دالةً
   *[other] { $count } دالة
} والاستدعاءات بينها، فتنزل من خطوة إلى أي دالة.

## سطر الأوامر: من مجلد إلى خريطته بأمر واحد (coevon map)
oneshot-unknown-language = لا توجد لغة واجهة باسم «{ $lang }». اختر إحدى اللغات: zh-CN وen وfr وes وru وar.
oneshot-not-a-folder = لا يوجد مجلد باسم { $path }. لرسم خريطة مجلد، اذكر مساره: coevon map path/to/project. ولبقية الأوامر، راجع coevon --help.
oneshot-too-broad = { $path } هو مجلدك الرئيسي أو مجلد فوقه أو جذر قرص، لذا يضم أكثر بكثير من مشروع واحد. ارسم خريطة مجلد مشروع بدلًا منه، مثل: coevon map path/to/project. ولرسمه رغم ذلك، أضف ‎--full.
oneshot-out-not-folder = { $path } ملف؛ والخيار ‎--out يحتاج إلى مجلد.
oneshot-no-place = لا يعرف Coevon أين يحفظ الخريطة. { $problem }حدّد مجلدًا بالخيار ‎--out <مجلد>.
oneshot-place-in-repo = مجلد الخريطة { $path } يتداخل مع هذا المستودع، وCoevon لا يكتب أبدًا داخل مستودع. عيّن COEVON_MAPS إلى مجلد خارجه، أو حدّد مجلدًا بالخيار ‎--out <مجلد>.
oneshot-out-in-repo = { $path } موجود داخل هذا المستودع، وCoevon لا يكتب أبدًا داخل مستودع. حدّد بالخيار ‎--out مجلدًا خارجه، أو احذف ‎--out لاستخدام المجلد الذي يحفظ فيه Coevon الخرائط.
oneshot-kept-unreadable = تعذّرت قراءة الخريطة المحفوظة لهذا المجلد ({ $path }). أضف ‎--refresh لرسم خريطة جديدة؛ ويبقى الملف القديم بجانبها.
oneshot-map-unreadable = تعذّرت قراءة الخريطة { $path }: { $problem }
oneshot-map-code-elsewhere = تقول الخريطة إن كودها في { $root }، وهذا الموضع ليس داخل { $folder }، لذا تعرض الصفحة الخريطة كما هي دون قراءة الكود أو التحقق منه.
oneshot-using-repo-map = استخدام خريطة المستودع نفسه، docs/arch-map.json
oneshot-repo-map-not-redrawn = لا تُعاد أبدًا رسم خريطة المستودع نفسه، لذا لا ينطبق عليها ‎--refresh؛ واستُخدمت كما هي.
oneshot-using-kept-map = استخدام الخريطة المحفوظة لهذا المجلد: قد تحمل تغييرات من شخص أو وكيل. لإعادة رسمها من الكود، أضف ‎--refresh (وتبقى الخريطة الحالية بجانبها).
oneshot-kept-backup = حُفظت الخريطة السابقة باسم { $path }.
oneshot-large = هذا المستودع أكبر من أن يُقرأ كوده كله دفعة واحدة، لذا فالخريطة نظرة عامة على المجلدات. لرؤية جزء منه بالتفصيل، ارسم خريطة مجلد فرعي، مثل: coevon map { $example }. ولقراءته كله، أضف ‎--full.
oneshot-large-no-drill = هذا المستودع أكبر من أن تُقرأ دواله كلها دفعة واحدة، لذا لا تنزل الصفحة أبعد من الخطوات. أضف ‎--full لتضمينها.
oneshot-no-reader = تعذّر استخدام قارئ الكود، لذا فالخريطة نظرة عامة على المجلدات بلا دوال. { $problem }
oneshot-no-code = لا شيء هنا يمكن وضعه على الخريطة في صورة دوال (قد يكون كله اختبارات أو أمثلة أو لغة لا يعرفها قارئ الكود)، لذا فالخريطة نظرة عامة على المجلدات.
oneshot-problems = لا تتطابق الخريطة والكود في { $count ->
    [zero] { $count } مواضع
    [one] موضع واحد
    [two] موضعين
    [few] { $count } مواضع
    [many] { $count } موضعًا
   *[other] { $count } موضع
}؛ تعرض الصفحة الخريطة كما هي:
oneshot-problems-more = …و{ $count } أخرى
oneshot-stage-counting = عدّ الملفات
oneshot-stage-page = إنشاء الصفحة
oneshot-done = { $project }: { $stages ->
    [zero] { $stages } أقسام
    [one] قسم واحد
    [two] قسمان
    [few] { $stages } أقسام
    [many] { $stages } قسمًا
   *[other] { $stages } قسم
}، { $steps ->
    [zero] { $steps } خطوات
    [one] خطوة واحدة
    [two] خطوتان
    [few] { $steps } خطوات
    [many] { $steps } خطوةً
   *[other] { $steps } خطوة
}، { $files ->
    [zero] { $files } ملفات
    [one] ملف واحد
    [two] ملفان
    [few] { $files } ملفات
    [many] { $files } ملفًا
   *[other] { $files } ملف
}، في { $seconds } ث. الصفحة: { $path }
oneshot-done-overview = نظرة عامة على مجلدات { $project }: { $stages ->
    [zero] { $stages } أقسام
    [one] قسم واحد
    [two] قسمان
    [few] { $stages } أقسام
    [many] { $stages } قسمًا
   *[other] { $stages } قسم
}، { $steps ->
    [zero] { $steps } خطوات
    [one] خطوة واحدة
    [two] خطوتان
    [few] { $steps } خطوات
    [many] { $steps } خطوةً
   *[other] { $steps } خطوة
}، { $files ->
    [zero] { $files } ملفات
    [one] ملف واحد
    [two] ملفان
    [few] { $files } ملفات
    [many] { $files } ملفًا
   *[other] { $files } ملف
}، في { $seconds } ث. الصفحة: { $path }
oneshot-page-drawing = جارٍ رسم خريطة { $project }…
oneshot-page-drawing-note = تتحول هذه الصفحة إلى الخريطة فور جاهزيتها.
oneshot-page-stopped = توقف رسم خريطة { $project }
oneshot-page-stopped-note = شغّل coevon map مرة أخرى لرسمها.
oneshot-page-failed = تعذّر رسم خريطة { $project }

## coevon trace, coevon report
trace-need = اكتب ما حدث بين علامتي اقتباس: coevon trace "رسالة الخطأ أو عنوان URL". لتتبع مكدس أو سجل، مرّره عبر الإدخال القياسي، مثل: coevon trace - < error.log
trace-brief-title = مشكلة في { $project }:
trace-brief-ask = اقرأ هذه المواضع أولًا بدل البحث في المشروع كله. مصدرها تحليل ساكن، فتأكد من السبب في الشيفرة قبل أي تغيير. ثم نفّذ أصغر إصلاح ممكن، واذكر ما غيّرته وكيف يمكن التحقق منه.
viewer-found = تتبع المشكلة
viewer-found-sub = من المشكلة إلى الشيفرة وراءها
viewer-found-start = ابدأ من هنا
viewer-found-next = الشيفرة المتصلة
viewer-found-links = كيف يتصل
viewer-found-none = لا شيء في الشيفرة يطابق هذا.
viewer-found-none-how = جرّب نص الخطأ كما هو، أو مسار URL، أو أسطر المكدس التي تذكر ملفاتك.
viewer-found-mount = تمت المطابقة بعد حذف { $prefix }، ويبدو أنها بادئة التطبيق.
viewer-found-template = طابقت رسالة تُملأ أجزاؤها المتغيرة عند التشغيل.
viewer-found-limited = لم تُفحص كل الملفات والروابط. قد يكون هناك المزيد.
viewer-found-static = وُجد هذا بقراءة الشيفرة دون تشغيل أي شيء، فتأكد من السبب قبل أي تغيير.
viewer-found-step = على الخريطة: { $step }
viewer-found-near = في الملف نفسه مع { $step }
viewer-found-recent = { $count ->
    [zero] لا إيداعات حديثة
    [one] إيداع حديث واحد
    [two] إيداعان حديثان
    [few] { $count } إيداعات حديثة
    [many] { $count } إيداعًا حديثًا
   *[other] { $count } إيداع حديث
}
viewer-found-uncommitted = معدّل وغير مودع
viewer-found-together = تغيّر { $changed }. عادةً يتغيّر معه { $missing }، لكنه لم يتغيّر هذه المرة.
viewer-found-calls = يستدعي
viewer-found-copy = نسخ لأداة ذكاء اصطناعي
viewer-found-copied = تم النسخ. الصقه في أداة الذكاء الاصطناعي.
viewer-found-show = عرض على الخريطة
report-title = تقرير تغييرات { $project } مقارنةً بـ { $base }
report-nothing = لم يتغير شيء منذ { $base }. لعرض إيداعات سابقة، حدّد إيداعًا أقدم، مثل: coevon report --since HEAD~1
report-no-git = يحتاج تقرير التغييرات إلى مستودع Git، فمنه يعرف Coevon ما تغيّر.
report-no-first-commit = لا يوجد أي commit في هذا المشروع بعد، فلا شيء للمقارنة به. أنشئ أول commit، وبعدها يمكن وصف التغييرات اللاحقة.
report-no-commit = لا يوجد إيداع { $commit } هنا.
report-allow-outside = { $path } ليس داخل المشروع. حدّد لـ --allow مسارًا يبدأ من مجلد المشروع.
report-testing = جارٍ تشغيل اختبارك: { $command }
report-test-not-started = تعذّر بدء الاختبار. { $problem }
viewer-report = تقرير التغييرات
viewer-report-sub = ما تغيّر، وما قد يتأثر، وما تم التحقق منه
viewer-report-ok = تغيّرت الملفات المسموح بها فقط، ونجح اختبارك.
viewer-report-look = تحقق قبل القبول. ما زالت هناك أسئلة مفتوحة أدناه.
viewer-report-stop = لا تقبل هذا بعد. راجع ما هو مُعلَّم أدناه.
viewer-report-what = ما الذي تغيّر
viewer-report-file-changed = معدّل
viewer-report-file-new = جديد
viewer-report-file-deleted = محذوف
viewer-report-affects = ما الذي قد يتأثر
viewer-report-uses = يستخدم { $name }
viewer-report-affects-none = لم يُعثر على دالة أخرى تستدعي ما تغيّر. قد تغيب الاستدعاءات التي تتحدد أثناء التشغيل.
viewer-report-unread = تعذّرت قراءة الدوال، لذا فالأثر غير معروف.
viewer-report-scope = هل التزم بالملفات المسموح بها؟
viewer-report-scope-in = { $count ->
    [zero] نعم. لا ملفات معدّلة.
    [one] نعم. الملف المعدّل مسموح به.
    [two] نعم. الملفان المعدّلان مسموح بهما.
    [few] نعم. كل الملفات المعدّلة وعددها { $count } مسموح بها.
    [many] نعم. كل الملفات المعدّلة وعددها { $count } مسموح بها.
   *[other] نعم. كل الملفات المعدّلة وعددها { $count } مسموح بها.
}
viewer-report-scope-out = { $count ->
    [zero] لا ملفات خارج الحد.
    [one] لا. تغيّر ملف واحد خارج الحد:
    [two] لا. تغيّر ملفان خارج الحد:
    [few] لا. تغيّرت { $count } ملفات خارج الحد:
    [many] لا. تغيّر { $count } ملفًا خارج الحد:
   *[other] لا. تغيّر { $count } ملف خارج الحد:
}
viewer-report-scope-none = لم يُحدَّد أي حد، فلا يمكن الحكم. أضف --allow مع ملف أو مجلد.
viewer-report-scope-stale = لم يعد الحد المحفوظ يطابق الخريطة، فلا يمكن الحكم. اختر الميزات المسموح بها من جديد.
viewer-report-split-index = تختلف النسخ المُعدّة للإيداع من هذه الملفات عن نسخ العمل. تُجرى الاختبارات على نسخ العمل. راجع التغييرات المُعدّة قبل الإيداع.
viewer-report-test = هل نجح الاختبار؟
viewer-report-test-none = لم يُشغَّل أي اختبار، فلا دليل هنا على أنه يعمل. أضف --test "أمر الاختبار".
viewer-report-test-ok = نجح: { $command } ({ $seconds } ث)
viewer-report-test-bad = فشل: { $command } (رمز الخروج { $code })
viewer-report-try = جرّب بنفسك
viewer-report-try-routes = تشغّل هذه العناوين شيفرة تغيّرت. افتح الصفحة التي تستخدمها وكرّر الإجراء مرة واحدة:
viewer-report-try-none = افتح التطبيق وكرّر ما طلبته مرة واحدة، ثم حدّث الصفحة وتأكد من بقاء النتيجة.
viewer-report-static = أُعدّ من Git والشيفرة دون نموذج ذكاء اصطناعي. وهو لا يحكم بأن التغيير يحقق ما أردته.
viewer-report-copy = نسخ التقرير
viewer-report-copied = تم نسخ التقرير.
viewer-report-scope-setup = يضيف إعداد Coevon تعليمات وخطافات وخريطة. إن كنت قد أعددته للتو، فأودِع هذه الملفات ولن تظهر في القائمة مجددًا.
guard-blocked = تم الحظر. هذا التعديل غير مسموح به.
guard-locked = ملف مقفل: { $file }
guard-allowed = المسموح به فقط: { $scope }
guard-protected = لا يمكن فتح قفل ملفات القواعد أو ملف الخريطة
guard-unreadable = تعذرت قراءة الملفات المسموح بها
guard-changed = تغيرت الخريطة أو المشروع. اختر من جديد ما يمكن تعديله.
guard-patch = تعذر التحقق من كل المسارات في التصحيح
guard-only-edit = يمكن تعديل الملفات المختارة فقط. لا يُسمح بإنشاء الملفات أو حذفها أو نقلها.
guard-event = تعذر التحقق من أداة التعديل والملف
guard-outside = المسار خارج مساحة العمل هذه
guard-none = لم يُحدَّد بعد ما يمكن تعديله
commit-blocked = { $count ->
    [one] أُوقف هذا الـ commit. ملف واحد خارج الملفات المسموح بها:
    [two] أُوقف هذا الـ commit. ملفان خارج الملفات المسموح بها:
    [few] أُوقف هذا الـ commit. { $count } ملفات خارج الملفات المسموح بها:
   *[other] أُوقف هذا الـ commit. { $count } ملفًا خارج الملفات المسموح بها:
}
commit-how = اطلب من أداة الذكاء الاصطناعي إعادة هذه الملفات، أو اختر بنفسك من جديد ما يمكن تغييره: coevon init --agents --allow
commit-no-map = خريطة Coevon لم تعد موجودة، لذلك لم يُفحص هذا الـ commit.
finish-title = تقرير Coevon: { $verdict }
finish-files = { $count ->
    [one] تغيّر ملف واحد.
    [two] تغيّر ملفان.
    [few] تغيّرت { $count } ملفات.
   *[other] تغيّر { $count } ملفًا.
}
finish-test = اختبارك: { $result }
finish-no-test = لم يُشغَّل أي اختبار.
finish-during-test = تغيّرت هذه الملفات أثناء الاختبار. ستُراجَع التغييرات المتبقية عند التوقف التالي.
finish-page = التقرير الكامل: { $path }
finish-failed = تعذر على Coevon كتابة التقرير: { $problem }
finish-too-long = استغرق وقتًا طويلًا في هذا المشروع. شغّل coevon report بنفسك.
guide-agent-commit-taken = لدى هذا المشروع فحص commit خاص به ({ $path }) ولم يغيّره Coevon. لإضافة هذا الفحص أيضًا، ضع السطر التالي فيه ثم أعد تشغيل الأمر من دون --commits:
    { $line }
finish-in = كلها مسموح بها.
finish-out = { $count ->
    [one] ملف واحد خارج الملفات المسموح بها:
    [two] ملفان خارج الملفات المسموح بها:
    [few] { $count } ملفات خارج الملفات المسموح بها:
   *[other] { $count } ملفًا خارج الملفات المسموح بها:
}
viewer-blocked-connected = محظور لكنه مرتبط بالملفات المسموح بها: قد يكون النطاق أضيق من اللازم
viewer-blocked-other = محظور ولا يرتبط مباشرة بالملفات المسموح بها: ربما خرجت الأداة عن المهمة
viewer-blocked-edit = تعديل
viewer-blocked-create = إنشاء
viewer-blocked-delete = حذف
viewer-blocked-move = نقل
viewer-blocked-times = عدد المحاولات: { $count }
viewer-blocked-via = مرتبط عبر { $name }
viewer-blocked-note = تسجّل الحماية الملف الذي أرادت الأداة تغييره، ولا تذكر الأداة السبب. تأتي الروابط من الشيفرة والخريطة، فراجع الملف قبل السماح به.
viewer-report-no-change = لم يتغيّر أي ملف.
blocked-title = تعديلات محظورة
blocked-files = الملفات: { $count }. المرتبطة بالمسموح بها: { $connected }
blocked-allow = السماح بهذا الملف
blocked-allow-tip = يضيف هذا الملف وحده بدءًا من التعديل التالي للأداة، ويبقى مسموحًا به حتى تختار الميزات القابلة للتعديل من جديد.
blocked-allowed = يمكن الآن تعديل { $file }.
viewer-widened-title = الملفات المسموح بها صراحةً
blocked-reason-placeholder = سبب السماح (اختياري، يظهر في التقارير)
blocked-reason-invalid = اكتب السبب في سطر واحد لا يتجاوز 240 حرفًا، أو اتركه فارغًا.
blocked-source-cli = سطر الأوامر
blocked-source-desktop = تطبيق سطح المكتب
blocked-actor = الحساب المحلي { $name }
blocked-prior-edits = التعديلات المحظورة قبل السماح: { $count } ({ $tools })
blocked-reason = السبب: { $reason }
finish-widened = عدد الملفات المسموح بها صراحةً: { $count }
blocked-audit-damaged = بعض سجلات الموافقة مفقودة أو تالفة. عُلّقت الموافقات الجديدة. احتفظ بنسخة من widened.jsonl ثم أعد اختيار الميزات القابلة للتعديل.
blocked-audit-missing = عدد ملفات النطاق الحالي التي لا يوجد لها سجل موافقة مطابق: { $count }.
blocked-audit-legacy = سجل قديم قد يعود إلى نطاق سابق
blocked-offer-changed = تغير النطاق أو الملف أو التعديلات المحظورة. راجع القائمة الحالية قبل المحاولة مجددًا.
blocked-read-failed = تعذرت قراءة السجلات المحلية. تحقق من النطاق المحفوظ وأعد فتح صفحة التغييرات.
guide-commit-in-use = تغيّرت أداة فحص الإيداع أو تخص شجرة عمل أو خريطة أخرى. أبقاها Coevon كما هي. راجع { $path } قبل تفعيل الفحص.
finish-state-unreadable = تعذّرت قراءة حالة التقرير أو كان حجمها كبيرًا جدًا. تم تخطّي الاختبار التلقائي. راجع finish-state.json أو أعد ضبط التقارير التلقائية.
finish-config-unreadable = تعذرت قراءة finish.json. لم يُشغّل أي اختبار تلقائي. تحقّق من إعدادات التقرير ثم أعد المحاولة.
viewer-blocked-unavailable = التعديل غير متاح. تحقّق من وجود الملف وصحة المسار وما إذا كان رابطًا.
blocked-log-damaged = بعض سجلات المنع تالفة. عُلّقت الموافقات الجديدة. احتفظ بنسخة من blocked.jsonl ثم امسح قائمة المنع وأعد محاولة التعديل.
map-project-docs-unsafe = تعذّر إنشاء الخريطة هنا. تأكد من أن docs مجلد عادي وأن الوجهة لم تُعَد توجيهها.
blocked-clear = مسح السجلات
blocked-clear-tip = ينسى هذه التعديلات المحظورة. يبقى النطاق كما هو.
blocked-not-offered = لا يمكن السماح بهذا الملف منفردًا: { $file }. اختر الميزات القابلة للتعديل من جديد.
finish-blocked = الملفات التي حُظر تعديلها: { $count }. المرتبطة بالمسموح بها: { $connected }

## 各系统自己的说法 · What each system calls things

menu-reveal-files = إظهار في المجلد
menu-reveal-finder = إظهار في Finder
tasks-open-in-files = فتح في مدير الملفات
tasks-open-in-finder = فتح في Finder
tasks-tests-can-only-run-unix = تشغّل الاختبارات برنامجًا واحدًا مباشرةً من دون صدفة أوامر. إذا كان الأمر يتضمن أنابيب أو &&، فضعه في ملف سكربت واكتبه هنا.
engine-installation-incomplete-unix = التثبيت ناقص: برنامج coevon غير موجود. أعد التثبيت.
host-installation-incomplete-unix = التثبيت ناقص: برنامج coevon-host غير موجود. أعد التثبيت.
mac-menu-file = ملف
mac-menu-edit = تحرير
mac-menu-view = عرض
mac-menu-project = المشروع
mac-menu-window = نافذة
mac-menu-help = مساعدة
mac-menu-about = حول Coevon
mac-menu-services = الخدمات
mac-menu-hide = إخفاء Coevon
mac-menu-others = إخفاء الآخرين
mac-menu-all = إظهار الكل
mac-menu-quit = إنهاء Coevon
mac-menu-close = إغلاق النافذة
mac-menu-undo = تراجع
mac-menu-redo = إعادة
mac-menu-cut = قص
mac-menu-copy = نسخ
mac-menu-paste = لصق
mac-menu-delete = حذف
mac-menu-select = تحديد الكل
mac-menu-minimize = تصغير
mac-menu-zoom = تكبير/تصغير
mac-language-again = أعد فتح Coevon لينعكس تخطيط النافذة أيضًا
mac-menu-front = إحضار الكل إلى الأمام
mac-menu-sidebar = إظهار الشريط الجانبي أو إخفاؤه
mac-menu-decisions = ما ينتظر قرارك
first-map-drafted = أُعدّت مسودة الخريطة الأولى. المراحل: { $stages }، الخطوات: { $steps }، ملفات المصدر: { $files }، يمكن الوصول إليها من خطوة: { $covered }، بلا دوال: { $without }. ‏{ $seconds } ث
first-map-overviewed = أُنشئت نظرة عامة على المجلدات. المراحل: { $stages }، الخطوات: { $steps }، المجلدات: { $folders }، الملفات: { $files }. ‏{ $seconds } ث
setup-name-the-map = حدّد أولًا خريطة المشروع باستخدام ‎--map <file>
setup-not-in-a-task = لا يمكن تغيير الاتصال بأدوات البرمجة من داخل مهمة
setup-path-unsafe = يحتوي المسار على رموز لا يمكن لأمر أن يحملها بأمان، لذلك لا يمكن تثبيت حماية التعديلات
setup-windsurf-apart = يحتفظ Windsurf بإعداداته لكل شخص. شغّل هذا وحده: coevon connect --client windsurf --apply
