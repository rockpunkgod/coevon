# Coevon's interface in Spanish. The same ids as zh-CN.ftl, which is the original; the window and the
# background service read the same file. Translated from the English, with the original beside it.

app-name = Coevon

## Feature map
nav-guide = Mapa de funciones
nav-guide-tip = Explora el proyecto y elige qué puede editar la IA
guide-intro = Desbloquea lo que quieras cambiar. En Detalles puedes ver el código.
guide-count = { $count } funciones
guide-search = Buscar función, página o archivo
guide-plan = Tus cambios
guide-locked = Todo está bloqueado. Elige una función.
guide-green = Editable
guide-red = Bloqueada
guide-diagnose = Revisar proyecto
guide-diag-search = Buscar solicitudes, campos o archivos
guide-diag-issues = Diferencias · { $errors }   Por revisar · { $review }
guide-diag-count = Coinciden { $messages } solicitudes de escritorio y { $web } web
guide-diag-note = Despliega para ver el código. Se comparan nombres, campos, algunos tipos, rutas y traducciones. Prueba el resultado al ejecutar el proyecto.
guide-diag-limited = Se han limitado algunas comprobaciones o resultados.
guide-diag-changed = Han cambiado las funciones. Vuelve a seleccionar las que permites modificar.
guide-diag-none = No se encontraron solicitudes compatibles. Esto no verifica el proyecto.
guide-diag-empty = No hay coincidencias.
guide-diag-refresh = Revisar de nuevo
guide-diag-source = Solicitud o referencia
guide-diag-receiver = Definición de la solicitud
guide-diag-schema = Campos esperados
guide-diag-handler = Procesamiento
guide-diag-candidate = Posible coincidencia
guide-diag-missing = Faltan campos · { $keys }
guide-diag-extra = Campos adicionales · { $keys }
guide-diag-matched = La solicitud coincide
guide-diag-unknownmethod = El receptor no reconoce esta solicitud. Revisa el nombre.
guide-diag-missingfields = Faltan campos obligatorios.
guide-diag-rejectedfields = El receptor rechaza los campos adicionales.
guide-diag-extrafields = El receptor podría ignorar estos campos sin declarar.
guide-diag-conditionalfields = Solo algunas ramas envían los campos esperados.
guide-diag-unverified = El código no permite verificar el nombre o los campos.
guide-diag-ambiguousserver = Hay varios receptores posibles.
guide-diag-ambiguoussender = Hay varios emisores posibles.
guide-diag-noserver = No se encontró el receptor.
guide-diag-nosender = Hay un receptor, pero no se pudo identificar el envío desde la aplicación.
guide-diag-requestenvelope = Parece faltar un campo principal de la solicitud. Revisa el método y los parámetros.
guide-diag-replyid = La ventana espera una respuesta por identificador. Comprueba que se envíe el id de esta solicitud.
guide-diag-reply = Lectura del identificador de la respuesta
guide-trace-open = Localizar error
guide-trace-paste = Pega las líneas con nombres de archivo y números de línea
guide-trace-local = La búsqueda es local. Elimina primero los datos privados.
guide-trace-find = Buscar ubicaciones
guide-trace-back = Volver
guide-trace-note = En orden de aparición. Verifica la versión del código, ya que las líneas pueden cambiar.
guide-trace-empty = Sin ubicaciones del proyecto. Verifica las rutas e incluye archivos y números de línea.
guide-trace-range = La línea no existe en el archivo. Verifica la versión.
guide-trace-unavailable = Archivo ilegible o demasiado grande.
guide-trace-steps = Pasos que usan el archivo
guide-trace-limited = Solo se muestran las primeras 64 ubicaciones.
guide-trace-long = Se superan los 256 KiB. Pega solo la traza.
guide-diag-unmatchedrequest = Ningún servicio coincide con el método y la ruta.
guide-diag-ambiguousrequest = Hay varias coincidencias. Comprueba qué servicio se usa.
guide-diag-unresolvedimport = No se encontró el componente o la función local.
guide-diag-skippedfile = No se pudo leer o analizar el archivo.
guide-diag-dynamicrequest = El método o la ruta se decide al ejecutar el proyecto.
guide-diag-methodmismatch = Esta ruta solo se encontró para { $methods }.
guide-diag-unobserved = Sin llamadas de escritorio · { $count }
guide-diag-nodesktopcall = No aparece en el código de escritorio revisado. Pueden usarlo las pruebas u otros clientes.
guide-diag-draft = Fuera del primer mapa · { $count }
guide-diag-withoutfunctions = Al crear el mapa no se reconocieron funciones.
guide-diag-unreached = Ningún paso del borrador llevaba a este archivo.
guide-diag-notindexed = No se pudo leer el archivo al crear el mapa.
guide-diag-translationcount = Se leyeron { $count } mensajes en { $files } archivos de idioma
guide-diag-invalidtranslation = No se pudo leer la traducción. Revisa las llaves, la sangría y los plurales.
guide-diag-duplicatetranslation = El mismo archivo define este mensaje dos veces.
guide-diag-missingtranslation = Otro idioma incluye este mensaje. Comprueba si falta traducirlo.
guide-diag-translationvariables = Los marcadores difieren entre idiomas.
guide-diag-varmissing = Faltan marcadores · { $keys }
guide-diag-varextra = Sobran marcadores · { $keys }
guide-diag-translation = Archivo de idioma
guide-diag-reference = Comparación
guide-diag-typemismatch = El tipo de dato no coincide con el esperado.
guide-diag-types = { $field } espera { $expected } y ha recibido { $actual }.
guide-type-text = texto
guide-type-number = un número
guide-type-boolean = un valor booleano
guide-type-list = una lista
guide-type-object = un objeto
guide-type-null = un valor nulo
guide-pending = Elegida, bloqueada
guide-unpick = Quitar de la selección
guide-picked = Selección actual · { $names }
guide-lock = Bloquear esta función
guide-unlock = Permitir que la IA modifique esta función en la copia
guide-readonly = Solo lectura
guide-allowed = Se puede editar { $names }
guide-affects = Puede afectar a { $names }
guide-handles = Procesa solicitudes de { $names }
guide-shows = Muestra { $names }
guide-requests = Envía solicitudes a { $names }
guide-page-name = Página de { $name }
guide-api-name = API de { $name }
guide-check = Revisa también { $names } al terminar
guide-affected-all = Ver el impacto · { $count } funciones
guide-impact-limited = Esta lista es parcial. Revisa el código y las pruebas.
guide-filter-all = Todas
guide-filter-pages = Páginas
guide-filter-api = API
guide-filter-selected = Selección
guide-filter-impact = Selección e impacto
guide-allowed-count = { $count } seleccionadas. Revísalas en Selección.

guide-goal = ¿Qué quieres cambiar?
guide-original = Objetivo inicial
guide-placeholder = Por ejemplo, enviar un solo recibo al pagar
guide-trial = Probar
guide-undo = Deshacer
guide-undo-tip = Comprueba conflictos. Confirma para deshacer el cambio integrado.
guide-undo-pick = ¿Qué cambio quieres deshacer?
guide-undo-preview = Comprobar si se puede deshacer
guide-nothing = No hay cambios integrados que deshacer
guide-preview-note = Prueba en una copia. El proyecto se actualiza cuando confirmes la integración.
guide-details = Detalles
guide-raw = Exportar diff completo de Git
guide-raw-saved = Diff guardado en la carpeta de la tarea
guide-evidence = Ver referencias
guide-inspect-map = Mapa de código
guide-rebuild-map = Reconstruir el mapa
guide-rebuild-map-tip = Crea y abre un borrador a partir del código actual y conserva el mapa original.
guide-clear = Bloquear todo
guide-reading = Buscando funciones y páginas…
guide-empty = No hay resultados. Consulta el mapa de código.
guide-more = Ver más (quedan { $count })
guide-file-count = Archivos editables · { $count }
guide-locked-files = Archivos compartidos bloqueados
guide-stays-locked = Los archivos compartidos con { $names } siguen bloqueados.
guide-shared-only = Una función no tiene archivos disponibles. Revisa los compartidos o desmárcala.
guide-shared-file = Otra función bloquea { $file }. Revisa tu selección.
guide-no-links = Sin más vínculos detectados. Comprueba la aplicación.
guide-incomplete = Archivos omitidos · { $skipped }. Referencias sin resolver · { $unmatched }. Puede faltar información.
guide-limited = Solo se muestran algunas relaciones. Revisa el mapa de código.
guide-not-mapped = Detectada en el código sin un paso en el mapa. Puedes consultarla, pero no autorizar cambios aquí.
guide-pin = Añadir al mapa
guide-pin-info = Solo se editará el mapa indicado. El código no cambia. Al guardar se bloquean todas las funciones y se conserva tu objetivo.
guide-pin-inside = El mapa está en el proyecto. Quedará un cambio sin confirmar.
guide-pin-added = Ya está en el mapa. Pulsa Bloqueado cuando quieras probar un cambio.
guide-stale = El mapa cambió. Vuelve a abrir el proyecto.
guide-unavailable = No se pueden cargar las funciones. Puedes ver el mapa de código.
guide-retry = Recargar
guide-enable = Activar pruebas
guide-enable-note = Coevon usará una copia y comprobará el alcance y la revisión antes de integrar.
guide-confirm = Revisar la prueba
guide-confirm-copy = Crear copia de prueba
guide-copy = Tu proyecto no cambia
guide-confirm-note = Tras crear la copia, inicia la IA en Tareas. No se aceptarán cambios fuera del alcance.
guide-role-details = Modelos, revisión y archivos
guide-review-pending = Termina la revisión pendiente.
guide-note-required = Describe el cambio en 1–2000 caracteres.

guide-explain = Explicar con IA
guide-explain-tip = Revisa el contexto y elige un modelo en el chat. Enviar puede tener coste.
guide-explain-which = ¿Qué función quieres entender? No hace falta desbloquearla.
guide-draft = Ver pregunta
guide-keep-draft = Chat conservado. Termina la respuesta o el borrador.
guide-prompt = Explica { $names } con palabras sencillas. Da nombres cortos, usos, páginas o acciones afectadas y una prueba manual. Cita solo los datos adjuntos, indica dudas y no edites archivos.

guide-report = Informe de cambios
guide-clean = Verificado. Todos los cambios están permitidos.
guide-unknown = Falta comprobar el alcance de los cambios.
guide-scope-error = Falló la comprobación del alcance. Abre Detalles.
guide-stop = Integración bloqueada
guide-resolve = Restaura antes los archivos bloqueados
guide-preflight-failed = No se creó la copia
guide-preflight-help = Falló la comprobación local de herramientas o permisos. Abre los detalles y revisa las opciones que aparecen debajo.
guide-switch-help = La herramienta actual no puede aislar los cambios. Al elegir Codex se comprueban los permisos sin iniciar el modelo ni cambiar los ajustes por defecto.
guide-switch = Usar Codex para { $role } esta vez
guide-preflight-ok = Comprobaciones locales correctas. Crear la copia no inicia la IA.
guide-outside = La prueba modificó { $names } sin autorización. Consulta los detalles.
guide-changed = { $names } · archivos modificados { $count }
guide-file-change = Archivos modificados · { $count }
guide-said = Resumen del autor · { $note }
guide-no-tests = Sin pruebas definidas. Comprueba a mano.
guide-failed = Pruebas fallidas · { $names }
guide-test-count = Comprobaciones verificadas · { $passed } / { $total }
guide-manual = Prueba «{ $names }» en un entorno de prueba. Compara el resultado con el objetivo y repite una acción que antes funcionaba.
guide-page-check = En pruebas abre { $page }, prueba «{ $names }», recarga y revisa el resultado.

guide-connect = Conectar IA
guide-editor-pick = Elige una herramienta local
guide-global = Se actualizará tu configuración. Todas las ventanas podrán consultar este proyecto en modo lectura. Se guardará una copia del archivo existente.
guide-local = Configura Claude Code solo para ti en este proyecto. Consultas de solo lectura.
guide-editor-none = No se encontró Cursor, Windsurf ni Claude Code. Instala y abre uno y vuelve a intentarlo.
guide-editor-save = Permitir solo lectura
guide-editor-saved = Configuración guardada. Recarga la herramienta y confirma que Coevon esté activo.
guide-editor-same = El proyecto ya estaba configurado. Sin cambios.
guide-backup = Copia anterior en { $file }
guide-editor-missing = Herramienta no encontrada. Revisa la instalación.
guide-editor-home = No se encontró la carpeta personal.
guide-editor-invalid = Se conservó la configuración. Revisa la ruta y el formato JSON.
guide-editor-conflict = Ya hay otra conexión o la configuración cambió. No se sobrescribió nada.
guide-editor-rollback-incomplete = No se pudieron deshacer algunos cambios. Revisa estos archivos antes de volver a intentarlo.
guide-editor-claude = Coevon no inicia Claude Code para configurarlo. Usa mcp-config para ver la configuración de solo lectura de este proyecto y añádela por el medio en el que confíes.
guide-agent-intro = Añade una guía breve al proyecto para localizar el inicio, comprobar efectos y leer las líneas necesarias. Se conservan las instrucciones existentes.
guide-agent-fallback = No se detectaron herramientas. Puedes añadir un AGENTS.md común.
guide-agent-protect = Limitar la edición directa a esta selección
guide-agent-select = Selecciona primero las funciones editables en el mapa. Un archivo compartido requiere todas sus funciones.
guide-agent-limit = { $tools } usará esta selección para ediciones directas. Archivos permitidos · { $count }. Activa los hooks en la herramienta. No cubre comandos ni otras escrituras.
guide-agent-saved-scope = Selección guardada para { $tools } · { $count } archivos. Deja la casilla vacía para conservarla.
guide-agent-current = Archivos de la selección anterior
guide-agent-local-paths = Estos archivos del proyecto limitan la edición. Revisa las rutas locales antes de confirmarlos.
guide-agent-mcp = Conectar también dos herramientas MCP de solo lectura
guide-agent-project-mcp = Añade la configuración MCP de solo lectura al proyecto. Revisa las rutas locales antes de confirmarla.
guide-agent-apply = Configurar proyecto
guide-agent-off = Quitar límites
guide-agent-off-note = Quitar los límites de edición directa de Coevon y conservar la guía y las conexiones de solo lectura.
guide-agent-remove = Quitar guía
guide-agent-remove-note = Quitar las instrucciones y rutas de Coevon. Se conservan el mapa, tus instrucciones y las conexiones MCP.
guide-agent-removed = Ajustes actualizados. Vuelve a cargar tu herramienta de IA.
guide-agent-ready = Consulta local verificada. Vuelve a abrir la herramienta de IA y revisa la configuración del proyecto.
guide-agent-probe = Falló la comprobación local. Revisa Coevon y el mapa.
guide-agent-stale = El mapa o la selección ha cambiado. Revisa las funciones editables.
guide-agent-no-hook = La edición directa se puede limitar en Codex y Claude Code.

guide-topic-refund = Reembolsos
guide-topic-checkout = Finalizar compra
guide-topic-login = Inicio de sesión
guide-topic-payment = Pagos
guide-topic-email = Correo
guide-topic-order = Pedidos
guide-topic-cart = Carrito
guide-topic-search = Búsqueda
guide-topic-profile = Perfil
guide-topic-settings = Ajustes
guide-topic-database = Base de datos

## Navigation
nav-explore = Explorar
nav-work = Trabajar con agentes
nav-graph = Mapa
nav-flow = Flujo
nav-modules = Interfaces
nav-todo = Pendientes
nav-changes = Cambios
nav-tasks = Tareas

## Title bar
title-decisions = Esperándote
title-decisions-count = { $count ->
    [0] Esperándote: nada
    [one] Esperándote: { $count } elemento
   *[other] Esperándote: { $count } elementos
}
title-business = Nuevo requisito
title-open-project = Abrir proyecto
title-switch-project = Cambiar de proyecto: { $name }

## More
menu-more = Más
menu-open-project = Abrir proyecto…
menu-open-map = Abrir archivo de mapa…
menu-reload = Volver a leer
menu-choose-repo = Elegir repositorio de código…
menu-reveal = Mostrar en el Explorador de archivos
menu-roles = Roles y modelos
menu-agents = Agentes del espacio de trabajo
menu-activity = Preguntas, propuestas de mapa y clasificación de funciones
menu-extensions = Extensiones
menu-strict = Flujo estricto: requisitos, asignación, revisión punto por punto
menu-appearance = Apariencia
menu-theme-system = Usar la configuración del sistema
menu-theme-light = Claro
menu-theme-dark = Oscuro
menu-motion = Animaciones
menu-motion-system = Usar la configuración de animación del sistema
menu-motion-on = Animaciones activadas
menu-motion-reduced = Reducir animaciones
menu-language = Idioma · Language
menu-map-language = Idioma del mapa
menu-map-language-auto = Usar el idioma de la interfaz
menu-language-system = Usar la configuración del sistema
menu-keys = Atajos de teclado

## Changes
changes-files = { $count ->
    [one] { $count } archivo cambiado
   *[other] { $count } archivos cambiados
}

## Background service
host-strict-off = El flujo estricto está desactivado. Actívalo en Más › Extensiones y vuelve a intentarlo.
host-language-unknown = Ese idioma no está disponible, así que la interfaz se queda como estaba.

## Tips
nav-graph-tip = Mapa (Ctrl+1)
nav-flow-tip = Flujo (Ctrl+2)
nav-modules-tip = Interfaces (Ctrl+3)
nav-todo-tip = Pendientes (Ctrl+4)
nav-changes-tip = Cambios aún sin commit, los haya hecho quien los haya hecho (Ctrl+5)
nav-tasks-tip = Tareas (Ctrl+6)
title-decisions-tip = Lo que te espera; elige uno para ir a donde se resuelve (Ctrl+J)
title-business-tip = Di lo que necesitas en términos de negocio y obtén primero un plan para revisar (Ctrl+N)
title-open-project-tip = Abrir un proyecto
title-project-tip = { $name }: cambiar a otro proyecto o abrir uno
title-pane = Panel lateral: detalles y chat
title-pane-tip = Panel lateral: detalles y chat (Ctrl+I)
title-search = Buscar pasos, interfaces, archivos o funciones
menu-open-project-tip = Elige la carpeta del código: se abre su mapa, o se hace un borrador a partir del código, sin modelo
menu-open-map-tip = Cuando el mapa se guarda aparte del código
menu-choose-repo-tip = Cuando el mapa no está en el repositorio de código, elige el repositorio al que pertenece
menu-strict-tip = Añade Tareas y Nuevo requisito; el mapa, los pendientes y los cambios siguen igual
menu-language-tip = El idioma de la interfaz; las palabras de un mapa son del proyecto y se quedan como están escritas

## Changes page
list-sep = ,{" "}
changes-title = Cambios
changes-reading = Leyendo el código
changes-reading-said = Una vez leído, los cambios aún sin commit de este repositorio aparecen aquí por paso. Un repositorio grande tarda unas decenas de segundos.
changes-unseen = Ahora no se pueden ver los cambios
drill-changes-incomplete = Puede que falten algunos cambios. Coevon volverá a intentarlo automáticamente.
changes-none = Aún no hay cambios
changes-none-said = Cuando tú o cualquier agente (Claude Code, Codex, Cursor…) modificáis código en este repositorio sin hacer un commit, aparece aquí en segundos y el paso se marca como cambiado en el mapa.
changes-sub = { $files ->
    [one] { $files } archivo cambiado
   *[other] { $files } archivos cambiados
} · en { $steps ->
    [one] { $steps } paso
   *[other] { $steps } pasos
}
changes-sub-outside = {" "}· { $count ->
    [one] { $count } archivo
   *[other] { $count } archivos
} fuera del mapa
changes-pulled-said = { $files ->
    [one] { $files } archivo
   *[other] { $files } archivos
} · en { $steps ->
    [one] { $steps } paso
   *[other] { $steps } pasos
}
changes-pulled-outside = {" "}· { $count } fuera del mapa
changes-pulled = Recién traído
changes-seen = Entendido
changes-seen-tip = Quita las marcas del mapa
changes-on-map = Mostrar en el mapa
changes-on-map-tip = Seleccionar este paso en el mapa
changes-last-order = Última orden: { $label }
changes-order-scope = Abarca { $files ->
    [one] { $files } archivo
   *[other] { $files } archivos
}. Copiar la siguiente orden la sustituye.
changes-out-of-scope = { $count ->
    [one] Se cambió { $count } archivo fuera de la orden
   *[other] Se cambiaron { $count } archivos fuera de la orden
}
changes-out-of-scope-tip = Una orden solo permite al agente cambiar los archivos que enumera; revisa aparte los cambios fuera de ella.
changes-in-scope = Todos los cambios están dentro de la orden
changes-no-function = Un cambio fuera de cualquier función
changes-lines = { $file } · líneas { $from }–{ $to }
changes-outside-order = Fuera de la orden
changes-see-code = Ver código
changes-see-code-tip = Entrar en esta función para ver su código y quién la llama
changes-open-file = Abrir archivo
changes-off-map = Cambios fuera del mapa
changes-off-map-said = Estos archivos cambiaron pero no pertenecen a ningún paso del mapa.
changes-check-problems = { $count ->
    [one] La comprobación del mapa encontró { $count } problema
   *[other] La comprobación del mapa encontró { $count } problemas
}
changes-check-said = Normalmente una función se renombró o se movió, así que su lugar en el mapa no se encuentra. Pasa esta orden a un agente; las actualizaciones del mapa que devuelva aparecen una a una encima del mapa para que elijas.
changes-copy-follow = Copiar la orden de actualización del mapa
changes-copy-follow-tip = Copiar para un agente: poner el mapa al día con el código

## To-do
todo-tab = Pendientes
todo-history-tab = Registro de cambios
todo-copy-selected = Copiar selección
todo-copy-selected-tip = Copiar los elementos marcados (Ctrl+Mayús+C)
todo-clear = Vaciar
todo-clear-tip = Quitar todos los elementos de la lista
todo-strict-on = Activar el flujo estricto
todo-strict-on-tip = También se activa o desactiva en Más › Extensiones
todo-title = Pendientes
todo-strict-tasks = { $count ->
    [one] Este proyecto tiene { $count } registro de tarea, del flujo estricto.
   *[other] Este proyecto tiene { $count } registros de tareas, del flujo estricto.
}
todo-selected = { $selected } de { $total } seleccionados
todo-empty = La lista de pendientes está vacía
todo-empty-said = Selecciona pasos en el mapa y elige «Añadir a pendientes», o genera un plan en el chat y pásalo aquí.
todo-go-graph = Elegir pasos en el mapa
todo-check-dispatch = Asignar { $item }
todo-check-select = Seleccionar { $item }
todo-place = Buscar { $item } en el mapa
todo-place-tip = Buscar en el mapa
todo-not-on-map = Este elemento aún no está ligado a ningún paso del mapa.
todo-approved-change = Cambio de mapa aprobado
todo-plan-item = Elemento del plan
todo-up = Subir { $item }
todo-down = Bajar { $item }
todo-remove = Quitar { $item } de la lista
todo-role-tip = El rol responsable aquí
todo-no-role = Sin rol
todo-no-role-tip = Decide quién es responsable antes de asignar
todo-places = { $count ->
    [one] { $count } lugar
   *[other] { $count } lugares
}
todo-writes-map = Actualiza el mapa
todo-keeps-map = No toca el mapa
todo-fix-map = Corregir el mapa
todo-draw-map = Dibujar el mapa
todo-map-only-tip = Solo cambia el archivo del mapa. Al terminar vuelve como una actualización del mapa para que la revises; surte efecto una vez revisada
todo-steps = { $count ->
    [one] { $count } paso
   *[other] { $count } pasos
}
todo-note-placeholder = Qué falla ahora y cómo debería quedar
todo-note-name = Nota de cambio para { $item }
todo-approved-fixed = Esto se aprobó y no se puede reescribir aquí. Para cambiarlo, envía una nueva propuesta.
todo-raw = Ver datos sin procesar
todo-files = Archivos que puede cambiar ({ $count } añadidos)
todo-files-placeholder = Más archivos, relativos al repositorio, uno por línea
todo-files-name = Archivos que { $item } puede cambiar
todo-give = Copiar para un agente
todo-give-tip = Copiar los elementos marcados como una sola orden con su alcance (Ctrl+Mayús+C)
todo-hand-over = Pasar a un agente
todo-hand-over-said = Los elementos marcados se convierten en una sola orden con su alcance: cambiar solo los archivos que enumera. Pégala a tu agente: Claude Code, Codex y Cursor sirven.
todo-pick-one = Marca primero al menos un elemento.
todo-changes-show = Mientras el agente trabaja, los pasos que cambia aparecen en la página Cambios.
todo-dispatch = Esta asignación
todo-dispatch-empty = Marca los elementos que asignar; aquí aparece la parte de cada rol.
todo-review = Revisar y asignar
todo-preparing = Comprobando el alcance de la tarea…
todo-review-next = Después verás los archivos de cada rol y lo que se enviará. Los worktrees solo se crean después de que confirmes.
todo-give-own-tip = No asignar: copiar una sola orden con su alcance para tu propio agente (Ctrl+Mayús+C)
todo-pick-first = Marca primero en la lista de pendientes lo que quieres copiar.
todo-order-label = Pendientes, { $count ->
    [one] { $count } elemento
   *[other] { $count } elementos
}
todo-copied = { $count ->
    [one] Copiado { $count } elemento.
   *[other] Copiados { $count } elementos.
}
todo-copied-paste = { $count ->
    [one] Copiado { $count } elemento; pégalo a tu agente.
   *[other] Copiados { $count } elementos; pégalos a tu agente.
}
todo-remove-ask = ¿Quitar { $item }?
todo-remove-said = Su nota y su alcance también se van. No se puede deshacer.
todo-remove-do = Quitar
todo-clear-ask = ¿Vaciar la lista de pendientes?
todo-clear-said = { $count ->
    [one] Se quitará el elemento. No se puede deshacer.
   *[other] Se quitarán los { $count } elementos. No se puede deshacer.
}
todo-history-empty = Aún no hay registro de cambios
todo-history-empty-said = Las tareas fusionadas y los cambios anotados a mano aparecen aquí por fecha.
todo-more = Más
todo-qa =
    P: { $question }
    R: { $answer }
todo-no-note = Sin nota
todo-locate = Buscar { $id }

## Page header
header-stages-steps = { $stages ->
    [one] { $stages } sección
   *[other] { $stages } secciones
} · { $steps ->
    [one] { $steps } paso
   *[other] { $steps } pasos
}
header-modules = { $modules ->
    [one] { $modules } interfaz
   *[other] { $modules } interfaces
} · { $links ->
    [one] { $links } conexión
   *[other] { $links } conexiones
}
header-graph-tip = La ruta principal va de izquierda a derecha; cada interfaz se coloca bajo la sección que más la usa
header-flow-tip = En el orden en que se ejecuta
header-all-edges = Todas las conexiones
header-all-edges-tip = Dibujar cada conexión entre pasos e interfaces
header-requirements = Estado de los requisitos
header-requirements-tip = Marcar cada paso con el estado de su requisito: en curso, esperándote, fallido, terminado
header-add-module = Añadir interfaz
header-add-module-name = Añadir un módulo de interfaz

## Assembly tray
tray-empty = Aún no hay pasos: elige Añadir a un proyecto nuevo… en un paso de otro repositorio
tray-count = { $steps ->
    [one] { $steps } paso
   *[other] { $steps } pasos
} · { $landed } ya incorporados
tray-project = Proyecto nuevo «{ $name }»
tray-open = Abrir
tray-open-tip = Abrir el mapa del proyecto nuevo
tray-next = Siguiente sin incorporar: { $id }
tray-next-tip = El paso cuyo código aún no está en el proyecto nuevo
tray-undo = Deshacer
tray-undo-tip = Deshacer el último cambio de ensamblaje (Ctrl+Z)
tray-redo = Rehacer
tray-redo-tip = Rehacer (Ctrl+Y)
tray-copy = Copiar orden de ensamblaje
tray-copy-tip = Enumera solo los archivos y funciones que lleva cada módulo, para tu agente
tray-name = Bandeja de ensamblaje
tray-undone = Deshecho: { $what }
tray-redone = Rehecho: { $what }

## Find in the repo group
library-empty-group = El grupo de repositorios está vacío. Añade primero repositorios en Grupo de repositorios, en el menú del proyecto.
library-placeholder = Nombres, descripciones o nombres de funciones, en cualquier idioma
library-title = Buscar en el grupo de repositorios
library-compare = Comparar
library-compare-tip = Elige de dos a cuatro pasos para comparar tamaño, interfaces, pruebas, llamadores y el último cambio
library-close = Cerrar
library-picked = { $count ->
    [one] { $count } paso elegido
   *[other] { $count } pasos elegidos
}
library-picked-max = ; cuatro como máximo
library-picked-more = ; elige uno más para comparar
library-none = No se encontró nada. Prueba con otras palabras o con un nombre de función.
library-found = { $count ->
    [one] { $count } encontrado
   *[other] { $count } encontrados
}
library-kind-stage = Sección
library-kind-step = Paso
library-kind-module = Interfaz
library-tick = Comparar { $repo } { $id } { $title }
library-row-name = { $title }, { $where }
compare-size = Tamaño
compare-size-said = { $files ->
    [one] { $files } archivo
   *[other] { $files } archivos
} · { $functions ->
    [one] { $functions } función
   *[other] { $functions } funciones
} · { $lines } líneas
compare-interfaces = Interfaces
compare-takes-from = Toma de
compare-tests = Pruebas
compare-tests-said = { $count ->
    [one] { $count } archivo de prueba la nombra
   *[other] { $count } archivos de prueba la nombran
}
compare-no-tests = No se encontraron pruebas
compare-callers = Llamada desde
compare-callers-said = unos { $count } lugares
compare-changed = Último cambio
compare-license = Licencia
compare-no-license = No se encontró ningún archivo de licencia
compare-share-alike = {" "}(pide que las obras derivadas se compartan igual)
compare-unknown-license = Tiene un archivo de licencia, pero no se reconoce cuál
compare-open = Abrir
compare-open-tip = Abrir el mapa de este repositorio con este paso seleccionado
compare-open-name = Abrir { $repo } { $id }
compare-title = Lado a lado
compare-approximate = Las pruebas y los llamadores se encuentran por nombre de función, así que los números son aproximados; las líneas cuentan los archivos donde está el código del paso.

## Repo group
group-drop = Añadir al grupo de repositorios
group-cloning = Clonando…
group-checking = Buscando actualizaciones…
group-pulling = Trayendo…
group-not-here = No está en este equipo
group-dirty = Tiene cambios sin commit
group-diverged = Ambos lados tienen commits nuevos
group-behind = { $count ->
    [one] { $count } commit por detrás
   *[other] { $count } commits por detrás
}
group-pulled = Commits nuevos recién traídos
group-no-map = Aún no hay mapa
group-latest = Al día
group-system = Mapa del sistema: los repositorios del grupo juntos
group-system-tip = Cada repositorio es un grupo; las conexiones entre ellos se deducen del código (interfaces de red, mensajes); las marcadas «quizá» no son seguras
group-current = Actual: { $name }
group-find = Buscar en el grupo de repositorios…
group-find-tip = Biblioteca de módulos: las secciones, pasos e interfaces de cada repositorio, por nombre, descripción o nombre de función
group-manage = Gestionar el grupo de repositorios…
group-start = Grupo de repositorios: ver varios repositorios juntos…
group-missing-here = Este repositorio no está en este equipo. Clónalo desde su dirección Git en el grupo de repositorios.
group-added = Añadidos al grupo de repositorios: { $names }.
group-no-git = { $names }: ahí no hay ningún repositorio Git.
group-already = Estos repositorios ya están en el grupo.
group-add-folder = Añadir carpeta…
group-add-folder-tip = Un repositorio, o una carpeta que contenga varios; también puedes arrastrar carpetas a la ventana
group-clone = Clonar desde una dirección Git…
group-clone-tip = Se clona con tu propio Git; no se guardan cuentas ni tokens
group-check = Buscar actualizaciones
group-check-tip = Preguntar al remoto de cada repositorio si hay commits nuevos; tu código no cambia
group-pull-all = Traer todo
group-pull-all-tip = Solo avance rápido; los repositorios con cambios sin commit o commits nuevos en ambos lados se dejan como están, y se explica por qué
group-hourly = Comprobar cada hora
group-hourly-tip = Preguntar en segundo plano a cada remoto si hay commits nuevos; tu código no cambia; lo nuevo aparece junto al repositorio
group-save = Guardar como archivo…
group-save-tip = Solo nombres y direcciones Git, ninguna ruta de este equipo; ponlo en el repositorio de tu equipo y los demás abrirán el mismo grupo
group-load = Abrir un archivo de grupo de repositorios…
group-load-tip = Un grupo que alguien guardó; los repositorios que faltan aquí se enumeran para clonarlos con un clic
group-title = Grupo de repositorios
group-close = Cerrar
group-said = Varios repositorios juntos: cada uno con su propio mapa, que se cambia desde el menú del proyecto (Ctrl+Mayús+1 a 9). Sacar uno del grupo no borra su carpeta.
group-empty = El grupo de repositorios está vacío. Añade una carpeta o clona desde una dirección Git.
group-row = { $name } ({ $short })
group-row-current = { $name } ({ $short }) · actual
group-open = Abrir
group-open-tip = Abrir el mapa de este repositorio
group-pull = Traer
group-pull-tip = Solo avance rápido
group-fetch = Clonar
group-fetch-tip = Clonar desde su dirección Git en una carpeta que elijas
group-fetch-name = Clonar { $name }
group-remove = Quitar
group-remove-ask = ¿Sacar { $name } del grupo de repositorios?
group-remove-said = Solo se saca del grupo; la carpeta y su código se quedan como están.
group-remove-tip = Sacarlo del grupo; la carpeta se queda
group-open-name = Abrir { $name }
group-pull-name = Traer { $name }
group-remove-name = Quitar { $name }
group-map-only = Solo mapa
group-map-only-name = { $name } solo mapa
group-map-only-tip = Para repositorios muy grandes: mostrar el mapa sin leer el código, para ahorrar memoria; la página Cambios, entrar bajo el mapa y las conexiones en el mapa del sistema quedan desactivadas para él
group-url-placeholder = https://… o git@…
group-url = Dirección Git
group-branch-placeholder = Rama (opcional)
group-branch = Rama
group-clone-title = Clonar desde una dirección Git
group-clone-where = Elegir dónde…
group-cancel = Cancelar
group-clone-said = Se clona con tu propio Git. No se guardan cuentas ni tokens; Git te pide iniciar sesión cuando lo necesita.
group-cloning-said = Clonando { $name }; aparecerá en el grupo de repositorios cuando termine.
group-file-name = grupo-de-repositorios
group-saved = Guardado. Ponlo en el repositorio de tu equipo y los demás abrirán el mismo grupo.
group-still-missing = Aún no están en este equipo: { $names }. Elige Clonar en la lista.
group-all-here = Todos los repositorios del grupo están en este equipo.
group-drawing = Dibujando el mapa del sistema: leyendo el mapa y el código de cada repositorio para encontrar sus conexiones…
group-not-drawn = No se dibujó el mapa del sistema.
group-drawn = Mapa del sistema: { $repos ->
    [one] { $repos } repositorio
   *[other] { $repos } repositorios
}, { $links ->
    [one] { $links } conexión
   *[other] { $links } conexiones
}
group-drawn-maybe = , { $count } de ellas solo quizá
group-drawn-lost = ; { $count } no se pudieron colocar en un paso
group-drawn-unread = ; { $names } solo mapa, así que no se dedujeron sus conexiones
group-drawn-end = .

## Putting a new project together
how-as-is = Usar tal cual
how-rework = Adaptar
how-reference = Solo de referencia
assembly-need-group = Añade primero este repositorio al grupo de repositorios (menú del proyecto › Grupo de repositorios); después sus pasos podrán ir a un proyecto nuevo.
assembly-to-last = Añadir al último proyecto nuevo: { $name }
assembly-to-new = Crear un proyecto nuevo…
assembly-name-placeholder = Nombre del proyecto nuevo (opcional; si no, el nombre de la carpeta)
assembly-name = Nombre del proyecto nuevo
assembly-add-title = Añadir { $steps } a un proyecto nuevo
assembly-add-do = Añadir
assembly-cancel = Cancelar
assembly-add-said = El mapa del proyecto nuevo es el plan de ensamblaje: cada paso anota el repositorio y el commit de donde vino; luego indica cómo se usa y qué añadir o quitar.
assembly-same-file = { $id } y { $with } traen los dos { $file }: antes de la orden, elige renombrar, fusionar o quedarte con uno
assembly-step-warning = { $id }: { $said }
assembly-added-warn = Añadido a { $project }: { $steps }. Ojo: { $warnings }.
assembly-added = Añadido a { $project }: { $steps }. Ábrelo para indicar cómo se usa cada uno y copiar la orden de ensamblaje.
assembly-warning-sep = ;{" "}
assembly-how = Cómo se usa
assembly-add = Para añadir
assembly-remove = Para quitar
assembly-reading = Leyendo el código del repositorio de origen para encontrar las funciones que lleva consigo…
assembly-plan-title = Cómo se usa { $id } { $title }
assembly-save = Guardar
assembly-from = Del { $step } de { $source }, commit { $commit }.
assembly-functions = Funciones que lleva consigo
assembly-cannot = Ahora no se puede calcular; la orden de ensamblaje las enumera como siempre.
assembly-took = { $files ->
    [one] { $files } archivo
   *[other] { $files } archivos
}, unas { $lines } líneas
assembly-took-needs = ; además llama a funciones de { $steps } en el origen
assembly-took-end = . Desmarca lo que se queda atrás.
assembly-function = { $file }  { $name } (líneas { $from }–{ $to })
assembly-keep = Llevar { $name }
assembly-writing = Redactando la orden de ensamblaje: leyendo el código de cada repositorio de origen para ver qué lleva cada módulo…
assembly-source-files = { $name }: { $files }
assembly-source-more = { $name }: { $files } y más ({ $count } archivos)
assembly-source-changed = Cambió un repositorio de origen: { $said }. Los repositorios de origen no deberían cambiar mientras se ensambla un proyecto; comprueba quién lo cambió.
assembly-copied = Orden de ensamblaje copiada; pégala a tu agente. Solo debe leer los archivos que enumera la orden.
assembly-order-label = Orden de ensamblaje
assembly-not-written = No se redactó la orden de ensamblaje.
assembly-copy = Copiar orden de ensamblaje
assembly-copy-tip = Enumera solo los archivos y funciones que lleva cada módulo, para tu agente

## Details pane
details-what-s-wrong-now = Qué falla ahora y en qué debe convertirse (puede quedar vacío; complétalo después de copiar)
details-notes = Notas
details-how-change = Cómo cambiarlo
details-copy-change-order = Copiar orden de cambio
details-copy-change-order-paste = Copiar la orden de cambio para pegarla a un agente (Ctrl+C)
details-add-do = Añadir a pendientes
details-add-do-list-hand = Añadir a la lista de pendientes, para pasarla más tarde a un agente (Ctrl+Intro)
details-preview-change-order = Vista previa de la orden de cambio
details-goals-pick-any = Objetivos (elige los que quieras)
details-write-change-order = Escribir una orden de cambio
details-properties = Propiedades
details-click-step-or-interface = Haz clic en un paso o una interfaz para ver su código y hasta dónde llegaría un cambio.
details-how-do-i-select = ¿Cómo selecciono varios?
details-shift-click-select-run = Mayús+clic para seleccionar un tramo; Ctrl+clic para añadirlos de uno en uno.
details-text = : { $note }
details-interface-module = Módulo de interfaz · { $group } · { $kind }
details-from = {" "}· de { $source }
details-enter-step = Entrar en este paso
details-enter-interface = Entrar en esta interfaz
details-see-functions-in-step = Ver las funciones de este paso y cómo se llaman entre sí (o haz doble clic, o pulsa Intro)
details-see-functions-use-or = Ver las funciones que la usan (o haz doble clic, o pulsa Intro)
details-stage-reviewed = Sección { $id } revisada
details-you-ve-looked-at = Ya viste cómo se divide esta sección y sus pasos; ya no se marca como borrador
details-draft-worked-out-from = { $id } { $name } es un borrador deducido del código; nadie lo ha revisado aún.
details-functions = Funciones
details-lines = { $file } · líneas { $line }–{ $end }
details-line = { $file } · línea { $line }
details-back-map-with-selected = Volver al mapa, con { $id } seleccionado
details-belongs = Pertenece a
details-function-isn-t-in = Esta función no está en ningún paso del mapa.
details-agent-changing-function = Un agente está cambiando esta función.
details-function-has-changes-not = Esta función tiene cambios sin commit.
details-ask = Preguntar
details-ask-about-function-step = Preguntar sobre esta función y el paso donde está
details-copy-change-order-for = Copiar una orden de cambio para esta función, para pegarla a tu agente
details-add-do-list-under = Añadir a la lista de pendientes, bajo el paso al que pertenece
details-open-in-vs-code = Abrir en VS Code
details-code = Código de { $str }
details-code-2 = Código
details-only-first-200-lines = Solo las primeras 200 líneas; el resto, en VS Code.
details-none = Ninguno
details-no = Sin { $label }
details-previous-step = Paso anterior
details-next-step = Paso siguiente
details-waiting-for-you = Esperándote
details-text-2 = { $asks }
details-count = { $count ->
    [one] { $count } lugar por comprobar
   *[other] { $count } lugares por comprobar
}
details-no-code-marked = Sin código indicado
details-text-3 = { $count }
details-found-automatically = Encontrado automáticamente: { $at }
details-written-in-map = Escrito en el mapa
details-conditions = Condiciones
details-facts = { $facts ->
    [one] { $facts } elemento
   *[other] { $facts } elementos
}
details-agent-work = Trabajo de agentes
details-working = { $working ->
    [one] { $working } tarea
   *[other] { $working } tareas
}
details-none-2 = Ninguno
details-acceptance-criteria = Criterios de aceptación
details-not-written-yet = Aún sin escribir
details-total = { $total ->
    [one] Escrito
   *[other] Los { $total } escritos
}
details-written = { $written } de { $total } escritos
details-history = Historial
details-count-2 = { $count ->
    [one] { $count } entrada
   *[other] { $count } entradas
}
details-used-by = La usan
details-no-steps = Ningún paso
details-settings = Ajustes
details-run-evidence = Evidencias de ejecución
details-evidence = { $evidence ->
    [one] { $evidence } registro
   *[other] { $evidence } registros
}
details-taking-brings = Llevarlo arrastra
details-files = { $files ->
    [one] { $files } archivo
   *[other] { $files } archivos
} · unas { $lines ->
    [one] { $lines } línea
   *[other] { $lines } líneas
}
details-open-see = Abrir para ver
details-reach = Alcance
details-reaches-nothing-else = No llega a nada más
details-reach-2 = { $reach ->
    [one] { $reach } lugar
   *[other] { $reach } lugares
}
details-no-code-location-recorded = Aún no hay ninguna ubicación de código registrada.
details-working-out = Calculando…
details-can-be-worked-out = Se podrá calcular cuando se haya leído el código; vuelve a abrirlo dentro de un momento.
details-files-2 = { $files ->
    [one] { $files } archivo
   *[other] { $files } archivos
}, unas { $lines ->
    [one] { $lines } línea
   *[other] { $lines } líneas
}, { $t ->
    [one] { $t } función
   *[other] { $t } funciones
}
details-uses-outside = ; usa { $outside ->
    [one] { $outside } función de biblioteca
   *[other] { $outside } funciones de biblioteca
}
details-also-needs-these-steps = ; también necesita estos pasos:{" "}
details-depends-on-no-other = ; no depende de ningún otro paso.
details-can-t-be-worked = Ahora no se puede calcular.
details-timing = Tiempos
details-state = Estado
details-settings-2 = Ajustes
details-records = Registros
details-pins = Pines
details-interrupts = Interrupciones
details-priority = { $get }  prioridad { $get2 }
details-no-step-uses-yet = Ningún paso la usa todavía.
details-via = Vía
details-attached = Conectados
details-requirements = Requisitos ({ $count })
details-version = Versión { $version }
details-item-by-item-review = Revisión punto por punto { $passed }/{ $total }
details-n-r = 
    {""}{ $r ->
    [one] { $r } más
   *[other] { $r } más
}
details-acceptance-conditions = Condiciones de aceptación
details-not-dispatched-yet = Aún no asignado.
details-version-2 = Versión { $version } · { $titled }
details-task-dispatched-from-version = Tarea asignada desde la versión { $version }
details-view-task = Ver tarea
details-view-task-2 = Ver tarea: { $name }, { $state }
details-open-questions = Preguntas abiertas ({ $count })
details-answer-sent = Respuesta enviada
details-related-map-proposals-waiting = Propuestas de mapa relacionadas pendientes de aprobación ({ $count })
details-proposal-handled = Propuesta resuelta
details-code-changed-so-old = El código cambió, así que el resultado anterior caducó y no cuenta como aprobado; vuelve a ejecutar las pruebas e impórtalas para recuperar el rojo o el verde.
details-some-bound-tests-failed = Algunas pruebas vinculadas fallaron o dieron error, así que no se aprueba.
details-all-bound-tests-pass = Todas las pruebas vinculadas pasan con el código actual.
details-state-no-results-imported = Estado: aún no se importaron resultados para las pruebas vinculadas.
details-review = Revisión { $result }: { $checkLabel } · { $reason }
details-claimed-agent-says = Reclamado (según el agente):{" "}
details-latest-progress-agent-says = Último avance (según el agente):{" "}
details-code-changed-so-old-2 = El código cambió, así que el resultado anterior no cuenta como aprobado; vuelve a ejecutar las pruebas e impórtalas para recuperar el rojo o el verde.
details-no-results-imported-yet = Aún no se importaron resultados para las pruebas vinculadas.
details-latest-review = Última revisión
details-no-agent-says-s = Ningún agente dice estar trabajando en este paso.
details-past-decisions = Decisiones anteriores ({ $count })
details-q = P:{" "}
details-options = Opciones:{" "}
details-text-4 = R:{" "}
details-your-note = Tu nota
details-question = Pregunta
details-asked = { $provider } preguntó
details-asked-in-task = Preguntado en la tarea «{ $named }»
details-asked-in-task-2 = Preguntado en una tarea
details-also-on = También en { $join }
details-how-are-these-criteria = ¿Para qué sirven estos criterios?
details-they-re-written-on = Se escriben en este paso y se guardan con el mapa. En la revisión cada uno se juzga como aprobado, no aprobado o imposible de saber; un paso sin criterios se revisa con el estándar general de entrega.
details-save-acceptance-criteria = Guardar criterios de aceptación
details-there-are-changes-not = Hay cambios aún no escritos en el mapa.
details-map-changed-or-step = El mapa cambió, o este paso ya no está en él, así que no se guardó nada. Lo que rellenaste sigue aquí.
details-writing-map = Escribiendo en el mapa…
details-written-map-stays-after = Escrito en el mapa; se mantiene al volver a abrirlo.
details-not-saved-what-you = No se guardó; lo que rellenaste sigue aquí:{" "}
details-reload-press-save =
    {""}
    Vuelve a leer el mapa (F5) y pulsa Guardar otra vez.
details-no-tests-bound-yet = Aún no hay pruebas vinculadas. Vincula casos de prueba de un informe JUnit y los resultados importados se muestran en cada paso en rojo, verde o caducado.
details-count-3 = { $count ->
    [one] { $count } caso de prueba vinculado
   *[other] { $count } casos de prueba vinculados
}: rojo si falla alguno, verde si pasan todos; cuando cambia el código, los resultados anteriores se marcan como caducados y no cuentan como aprobados.
details-bound-tests-one-per = Pruebas vinculadas (una por línea, como classname::name de JUnit)
details-save-bindings = Guardar vínculos
details-import-test-results = Importar resultados de pruebas
details-junit-xml-file-in = Un archivo JUnit XML del espacio de trabajo, como build/test-results.xml
details-import = Importar
details-written-map = Escrito en el mapa.
details-importing = Importando…
details-imported-refreshing-red-green = Importado; actualizando el rojo y el verde en el mapa.
details-not-imported = No se importó:{" "}
details-saved-with-time-was = Guardado con la hora en que se adjuntó, mostrado tal cual.
details-open-code = Abrir código { $a }
details-open = Abrir { $fullPath }
details-copy-code-location = Copiar ubicación del código { $a }
details-code-location-copied = Ubicación del código copiada
details-copy-code-location-2 = Copiar ubicación del código
details-anchors = { $anchors ->
    [one] { $anchors } más
   *[other] { $anchors } más
}
details-count-4 = { $count ->
    [one] { $count } elemento
   *[other] { $count } elementos
} · { $join }
details-one-continuous-run = {" "}· un tramo continuo
details-code-count = Código ({ $count ->
    [one] { $count } archivo
   *[other] { $count } archivos
})
details-trace-along-data-control = Seguir el flujo de datos y de control
details-text-5 = { $text } { $n }
details-trace-n = Seguir { $text }, { $n ->
    [one] { $n } lugar
   *[other] { $n } lugares
}
details-what-changing-would-reach = Hasta dónde llegaría cambiar esto (D)
details-what-depends-on-u = De qué depende esto (U)
details-downstream = Aguas abajo
details-upstream = Aguas arriba
details-level = Nivel { $key }: { $join }{ $ids }
details-in-all = , { $count } en total

## Map data
mapdata-model = , modelo { $modelText }.
mapdata-claude-code-sends-list = Claude Code envía la lista y el contenido del proyecto que necesita a Anthropic, a través de Proxy Guard
mapdata-claude-code-sends-list-unix = Claude Code envía la lista y el contenido del proyecto que necesita a Anthropic
mapdata-gemini-agy-sends-list = Gemini (agy) envía la lista y el contenido del proyecto que necesita a Google (sin pasar por Claude Proxy Guard)
mapdata-gemini-agy-sends-list-unix = Gemini (agy) envía la lista y el contenido del proyecto que necesita a Google
mapdata-codex-sends-list-project = Codex envía la lista y el contenido del proyecto que necesita a OpenAI
mapdata-runs-list = { $displayName } ejecuta la lista
mapdata-claude-code-sends-plan = Claude Code envía el plan y el contenido del proyecto que necesita a Anthropic, a través de Proxy Guard
mapdata-claude-code-sends-plan-unix = Claude Code envía el plan y el contenido del proyecto que necesita a Anthropic
mapdata-gemini-agy-sends-plan = Gemini (agy) envía el plan y el contenido del proyecto que necesita a Google (sin pasar por Claude Proxy Guard)
mapdata-gemini-agy-sends-plan-unix = Gemini (agy) envía el plan y el contenido del proyecto que necesita a Google
mapdata-codex-sends-plan-project = Codex envía el plan y el contenido del proyecto que necesita a OpenAI
mapdata-carries-out-plan = { $displayName } lleva a cabo el plan
mapdata-text = { $label } ({ $agentName })
mapdata-map-empty = El mapa está vacío

## Change orders: how to change, and what for
action-optimize = Mejorar esta parte
action-change = Cambiar cómo funciona
action-before = Añadir un paso antes
action-after = Añadir un paso después
action-config = Cambiar la configuración de la interfaz
action-remove = Quitar
action-ask = Preguntar primero
goal-accurate = Más preciso
goal-faster = Más rápido
goal-cheaper = Más barato
goal-steadier = Más estable
goal-lighter = Que gaste menos recursos
goal-maintainable = Más fácil de mantener

## Tasks
tasks-read-tasks-again = Volver a leer las tareas
tasks-phases = Fases
tasks-you = Tú
tasks-pick-task = Elige una tarea
tasks-task-s-progress-its = Aquí se muestran el avance de la tarea, sus evidencias y lo que tienes que decidir.
tasks-no-tasks-yet = Aún no hay tareas
tasks-in-do-list-tick = En la lista de pendientes, marca elementos y elige Revisar y asignar. Cuando lo confirmes, la tarea aparece aquí.
tasks-open-do-list = Abrir la lista de pendientes
tasks-couldn-t-read-tasks = No se pudieron leer las tareas: { $error }
tasks-project-has-no-tasks = Este proyecto aún no tiene tareas.
tasks-text = { $count ->
    [one] { $count } tarea
   *[other] { $count } tareas
}
tasks-waiting-for-you = Esperándote ({ $count })
tasks-in-progress = En curso
tasks-waiting-for-you-2 = Esperándote
tasks-finished = Terminadas
tasks-older-task = Tarea antigua
tasks-record-only = Solo consulta
tasks-requirement = Requisito: { $goal }{ $wanted }
tasks-round = Ronda { $n }
tasks-text-2 = { $title } ({ $more ->
    [one] { $more } más
   *[other] { $more } más
})
tasks-text-3 = { $id } { $card }{ $origin }
tasks-waiting-for-you-3 = , esperándote: { $title }
tasks-text-4 = , { $more ->
    [one] { $more } más
   *[other] { $more } más
}
tasks-back-task-list = Volver a la lista de tareas
tasks-round-2 = Ronda { $attempt }
tasks-open-task-worktree-in = Abrir el worktree de la tarea en VS Code
tasks-open-in-file-explorer = Abrir en el Explorador de archivos
tasks-worktree-folder-no-longer = La carpeta del worktree ya no existe.
tasks-copy-worktree-path = Copiar ruta del worktree
tasks-worktree-path-copied = Ruta del worktree copiada
tasks-task-questions-map-proposals = Preguntas de la tarea, propuestas de mapa y clasificación de funciones
tasks-hand-over-phase = Relevar la fase…
tasks-send-back-start-new = Devolver y empezar una nueva ronda…
tasks-copy-task-summary = Copiar resumen de la tarea
tasks-external-tracker-reference = Referencia del gestor externo…
tasks-past-task-records = Registros de tareas anteriores
tasks-more-task-actions = Más acciones de la tarea
tasks-from-requirement-version = De un requisito · versión { $version }
tasks-task-does = Esta tarea hace:{" "}
tasks-older-task-2 = Es una tarea antigua
tasks-you-can-see-its = Puedes ver su registro y sus cambios actuales, pero no puede continuar desde aquí.
tasks-now = Ahora
tasks-no-new-action-yet = Aún no hay ninguna acción nueva
tasks-step-quick-runs-end = Este paso es rápido y llega hasta el final; no se puede detener a medias.
tasks-what-do-now = Qué hacer ahora
tasks-who-s-next-which = Aquí se indica a quién le toca y qué botón pulsar. Cada paso espera tu visto bueno.
tasks-stopping = Deteniendo…
tasks-stop-keep-worktree = Detener y conservar el worktree
tasks-check-unfinished-runs = Comprobar ejecuciones sin terminar
tasks-start-new-round = Empezar una nueva ronda…
tasks-review-what-will-be = Revisar lo que se va a fusionar
tasks-revert-merge = Revertir esta fusión…
tasks-first-prepares-revert-commit = Primero prepara un commit de reversión para que lo revises; la rama de destino solo cambia después de que confirmes
tasks-go = Ir a { $next }
tasks-start = Iniciar { $provider }
tasks-start-independent-review = Iniciar revisión independiente
tasks-review-by-hand = Revisar a mano
tasks-review-by-hand-2 = Revisarla a mano
tasks-phase-s-usage = Uso de esta fase: { $text }
tasks-review-you = Revisión: tú
tasks-review = Revisión: { $job } ({ $checker })
tasks-review-2 = Revisión: { $checker }
tasks-phase = Fase { $role } { $state }, { $duty }
tasks-text-5 = { $role }: { $duty }
tasks-changed-files = Archivos cambiados
tasks-no-changes = Sin cambios
tasks-text-6 = { $n ->
    [one] { $n } archivo
   *[other] { $n } archivos
}
tasks-none-out-bounds = { $files }, ninguno fuera de alcance
tasks-some-out-bounds = { $files }, algunos fuera de alcance
tasks-running = En ejecución
tasks-not-yet = Aún no
tasks-passed = Aprobado
tasks-sent-back = Devuelto
tasks-waiting-for-your-review = Esperando tu revisión
tasks-not-reviewed-yet = Aún sin revisar
tasks-progress = Avance
tasks-check = Comprobación
tasks-setup = Configuración
tasks-activity = Actividad
tasks-no-records-yet = Aún no hay registros
tasks-pages = { $pages } páginas
tasks-text-7 = { $log ->
    [one] { $log } entrada
   *[other] { $log } entradas
}
tasks-delivery-note = Nota de entrega
tasks-delivered = Entregado
tasks-not-delivered-yet = Aún sin entregar
tasks-review-evidence = Evidencias de la revisión
tasks-red-lines = Líneas rojas
tasks-text-8 = { $total ->
    [one] Aprobada
   *[other] Las { $total } aprobadas
}
tasks-passed-2 = { $passed } de { $total } aprobadas
tasks-check-failed = Falló la comprobación
tasks-checking = Comprobando
tasks-not-checked-yet = Aún sin comprobar
tasks-required-tests = Pruebas obligatorias
tasks-text-9 = { $count ->
    [one] { $count } prueba
   *[other] { $count } pruebas
}
tasks-item-by-item-review = Revisión punto por punto
tasks-steps-compared = Pasos comparados
tasks-not-compared-yet = Aún sin comparar
tasks-comparing = Comparando
tasks-outside-plan = { $count ->
    [one] { $count } paso
   *[other] { $count } pasos
} fuera del plan
tasks-all-within-plan = Todo dentro del plan
tasks-frozen-settings = Ajustes congelados
tasks-set-at-dispatch-they = Fijados al asignar; no cambian
tasks-not-passed = Fallido
tasks-not-relevant-phase = No aplica a esta fase
tasks-can-t-be-verified = No se puede verificar
tasks-no-verdict-yet = Aún sin veredicto
tasks-needs-reason-at-sign = Necesita un motivo en la aprobación final
tasks-reason-written = Motivo escrito
tasks-verdict-missing = Falta el veredicto
tasks-text-10 = { $count ->
    [one] Comprobado
   *[other] Los { $count } comprobados
}
tasks-checked = { $done } de { $count } comprobados
tasks-task-has-no-item = Esta tarea no tiene revisión punto por punto: viene de un pendiente escrito a mano, de un plan técnico o de una versión anterior a la actualización. La aprobación final solo mira el veredicto de revisión de cada fase.
tasks-when-does-item-pass = ¿Cuándo se aprueba un punto?
tasks-item-passes-when-at = Un punto se aprueba cuando al menos una fase lo da por aprobado y ninguna lo da por no aprobado. Si todas las fases lo juzgan como que no aplica o no pueden verificarlo, la aprobación final necesita un motivo por escrito.
tasks-item = Punto { $key }
tasks-no-phase-has-given = Ninguna fase ha dado aún un veredicto.
tasks-text-11 = { $role }: { $verdictLabel }{ $v }
tasks-after-delivery-compares-steps = Tras la entrega, aquí se comparan los pasos que el plan pensaba cambiar con los que realmente cambiaron.
tasks-comparing-steps-actually-changed = Comparando los pasos que realmente cambiaron…
tasks-find-step-on-map = Buscar este paso en el mapa
tasks-none = Ninguno.
tasks-clear-marks-on-map = Quitar las marcas del mapa
tasks-see-these-steps-on = Ver estos pasos en el mapa
tasks-what-if-steps-outside = ¿Y si cambiaron pasos fuera del plan?
tasks-steps-changed-outside-plan = Los pasos cambiados fuera del plan son solo un aviso y no frenan la aprobación final; cambiar archivos que no debían cambiarse sigue contando contra las líneas rojas.
tasks-item-2 = Punto { $key }: { $text }
tasks-why-item-can-be = Por qué este punto puede aprobarse sin verificación
tasks-these-items-weren-t = Estos puntos no se verificaron; la aprobación final necesita un motivo
tasks-write-reason-sign-off = Escribir el motivo y aprobar
tasks-every-phase-judged-not = Todas las fases lo juzgaron como que no aplica o no pudieron verificarlo. La aprobación final necesita un motivo por escrito, que va al registro de la tarea.
tasks-latest = Lo más reciente
tasks-newer = Más recientes
tasks-older = Más antiguos
tasks-earliest = Lo más antiguo
tasks-page = Página { $page } de { $pages }
tasks-waiting-for-first-action = Esperando el primer registro de acción
tasks-text-12 = 
    {""}{ $moreFiles ->
    [one] { $moreFiles } archivo más
   *[other] { $moreFiles } archivos más
}
tasks-see-raw-data = Ver datos sin procesar { $facts }
tasks-only-first-2-000 = Solo se muestran los primeros 2.000 caracteres.
tasks-read-worktree-changes = Leer los cambios del worktree
tasks-see-phase-s-changes = Ver los cambios de la fase
tasks-files-phase-delivered = Los archivos que entregó esta fase
tasks-changes-are-read-once = Los cambios se leen cuando termina la ejecución.
tasks-reading-actual-changes-since = Leyendo los cambios reales desde la asignación…
tasks-no-changes-2 = Sin cambios.
tasks-text-13 = { $changes ->
    [one] { $changes } archivo más
   *[other] { $changes } archivos más
}
tasks-phase-hasn-t-delivered = Esta fase aún no ha entregado.
tasks-text-14 = { $count ->
    [one] { $count } archivo cambiado
   *[other] { $count } archivos cambiados
}
tasks-passed-3 = Aprobada
tasks-sent-back-2 = Devuelta
tasks-round-3 = { $who } · ronda { $attempt }
tasks-phase-hasn-t-been = Esta fase aún no se ha revisado.
tasks-reason-for-passing-or = Motivo para aprobar o devolver
tasks-say-what-you-checked = Di qué comprobaste o qué debe cambiar
tasks-i-ve-checked-under = He comprobado { $t ->
    [one] el archivo
   *[other] los { $t } archivos
} de «Archivos cambiados»
tasks-choose-verdict = Elegir un veredicto
tasks-verdict-for-item = Veredicto del punto { $key }
tasks-basis-what-you-looked = Fundamento: qué miraste y cómo lo juzgaste
tasks-basis-for-item = Fundamento del punto { $key }
tasks-mark-rest-as-passed = Marcar el resto como aprobados, con el motivo de arriba
tasks-pass-by-hand = Aprobar a mano
tasks-send-back-by-hand = Devolver a mano
tasks-read-worktree-changes-first = Lee primero los cambios del worktree. Una revisión a mano solo vale para lo que has visto.
tasks-check-changes-first-then = Comprueba primero los cambios y luego marca la casilla de arriba.
tasks-every-acceptance-condition-needs = Cada condición de aceptación necesita un veredicto y un fundamento.
tasks-fill-in-reason-first = Rellena primero el motivo.
tasks-one-item-was-judged = Un punto se marcó como «Fallido», así que esta fase solo puede devolverse.
tasks-checking-task-s-evidence = Comprobando las evidencias de la tarea…
tasks-red-lines-are-checked = Las líneas rojas se comprueban cuando termina este paso.
tasks-no-required-tests-were = No se fijaron pruebas obligatorias al asignar.
tasks-tests-can-be-seen = Las pruebas se podrán ver y ejecutar cuando termine este paso.
tasks-couldn-t-read-test = No se pudieron leer los resultados de las pruebas.
tasks-reading-test-results = Leyendo los resultados de las pruebas…
tasks-exit-code = Código de salida { $code }
tasks-report = Informe { $getFileName }
tasks-archmap-s-own-map = Es la comprobación de mapa propia de Coevon; se ejecuta sola en la revisión, sin comando que rellenar.
tasks-saved-command-contains-credentials = El comando guardado contiene credenciales, así que no se muestra aquí. Puedes ejecutar el comando original o escribir uno nuevo completo para sustituirlo.
tasks-program = Programa
tasks-for-example-python = Por ejemplo, python
tasks-arguments = Argumentos
tasks-for-example-m-pytest = Por ejemplo, -m pytest -q
tasks-time-limit-in-seconds = Tiempo máximo en segundos
tasks-program-2 = Programa ({ $name })
tasks-arguments-2 = Argumentos ({ $name })
tasks-time-limit-in-seconds-2 = Tiempo máximo en segundos ({ $name })
tasks-save-run = Guardar y ejecutar
tasks-enter-program-s-name = Escribe el nombre del programa o su ruta completa.
tasks-can-t-find-program = No se encuentra el programa «{ $name }». Indica su ruta completa o instálalo primero.
tasks-arguments-have-unmatched-quote = Los argumentos tienen una comilla sin cerrar; revísalos.
tasks-at-most-512-arguments = Como máximo 512 argumentos, ninguno demasiado largo y ninguno con un carácter nulo.
tasks-run-again = Ejecutar otra vez
tasks-tests-can-only-run = Las pruebas solo pueden ejecutar directamente programas .exe. Para un script .cmd como npm, pon node como programa y el script que ejecuta como argumento.
tasks-program-must-be-inside = El programa debe estar dentro de la carpeta del proyecto o indicarse con su ruta completa.
tasks-text-15 = { $provider } · { $reviewModel } · { $s }
tasks-role = Rol
tasks-implementation = Implementación
tasks-text-16 = { $provider } · { $model } · { $s }
tasks-review-3 = Revisión
tasks-delivered-first = Entregado antes
tasks-allowed-files = Archivos permitidos
tasks-frozen-at-dispatch-they = Congelados al asignar; no cambian durante la ejecución.
tasks-see-frozen-prompt-settings = Ver el prompt y los ajustes congelados
tasks-update-note = Nota de actualización
tasks-commit-message = Mensaje de commit
tasks-apply-map-update = Aplicar la actualización del mapa
tasks-apply-confirmed-map-update = Aplicar la actualización del mapa confirmada
tasks-commit-merge-update-external = Hacer el commit, fusionar y actualizar el mapa externo
tasks-commit-fast-forward-merge = Hacer el commit y fusionar en avance rápido
tasks-confirm-commit-fast-forward = Confirmar el commit y la fusión en avance rápido
tasks-fill-in-message-first = Rellena primero el mensaje.
tasks-target-branch = Rama de destino { $target }
tasks-merges-only-what-was = Solo fusiona lo que se revisó
tasks-applies-only-confirmed-map = Solo aplica la actualización del mapa confirmada
tasks-text-17 = { $count ->
    [one] { $count } archivo cambiado
   *[other] { $count } archivos cambiados
}
tasks-external-map-updated-too = También se actualiza el mapa externo
tasks-external-map = Mapa externo
tasks-original-backed-up-task = Antes se guarda una copia del original en la carpeta de la tarea.
tasks-see-map-changes = Ver los cambios del mapa
tasks-cancel-merge = Cancelar la fusión
tasks-revert-merge-2 = Revertir esta fusión
tasks-can-t-revert-now = Ahora no se puede revertir
tasks-text-18 = { $when }  { $subject }
tasks-these-files-were-changed = Estos archivos volvieron a cambiar después de la fusión. Resuelve primero esos cambios y luego revierte.
tasks-changes-target-branch = Cambia la rama de destino
tasks-revert-commit-added-on = Se añade un commit de reversión en la rama de destino que devuelve los archivos de abajo a como estaban antes de la fusión. No se tocan los cambios sin commit del espacio de trabajo.
tasks-merge-put-back-before = La fusión vuelve a antes de que ocurriera. No se tocan los cambios sin commit del espacio de trabajo.
tasks-put-back = { $count ->
    [one] Se restaura { $count } archivo
   *[other] Se restauran { $count } archivos
}
tasks-external-map-also-goes = El mapa externo también vuelve a su versión de antes de la fusión; antes se guarda aparte el archivo actual.
tasks-revert-commit-will-say = El commit de reversión dirá:{" "}
tasks-revert-commit-ordinary-commit = El commit de reversión es un commit normal. Si más adelante hace falta, Git puede revertirlo a su vez.
tasks-why-you-re-reverting = Por qué reviertes (va al registro de la tarea)
tasks-for-example-after-release = Por ejemplo: tras el lanzamiento, la página de reembolsos mostraba algo erróneo
tasks-why-you-re-reverting-2 = Por qué reviertes
tasks-confirm-reverting-merge = Confirmar la reversión de esta fusión
tasks-merge-was-reverted = Se revirtió esta fusión
tasks-write-why-you-re = Escribe primero por qué reviertes.
tasks-usage = Uso: { $line }
tasks-why-start-new-round = Por qué empezar una nueva ronda
tasks-say-what-needs-change = Di qué debe cambiar. Esto va al agente de la próxima ronda.
tasks-send-back-start-new-2 = Devolver y empezar una nueva ronda
tasks-new-round = Nueva ronda
tasks-worktree-its-changes-are = Se conservan el worktree y sus cambios. La entrega y la revisión de la ronda anterior quedan solo como registro; hay que entregar y revisar otra vez.
tasks-limits-for-new-round = Límites de la nueva ronda: déjalos para mantenerlos, cámbialos para fijar otros, vacíalos para no tener límite.
tasks-no-limit = Sin límite
tasks-leave-empty-for-no = Dejar vacío para no tener límite
tasks-most-actions = Máximo de acciones
tasks-most-minutes = Máximo de minutos
tasks-agent-hand-over = Agente que releva
tasks-model-hand-over = Modelo que releva
tasks-reasoning-effort = Esfuerzo de razonamiento
tasks-model-default = Valor predeterminado del modelo
tasks-why-hand-over = Por qué relevar
tasks-hand-over-phase-2 = Relevar la fase · { $role }
tasks-confirm-hand-over = Confirmar el relevo
tasks-pass-phase-another-agent = Pasar esta fase a otro agente para que continúe. El motivo y lo que se traspasa van al registro de la tarea; la revisión sigue igual.
tasks-tracker-name = Nombre del gestor
tasks-task-number-or-link = Número o enlace de la tarea
tasks-or-paste-reference-json = O pega el JSON de referencia
tasks-external-tracker-reference-2 = Referencia del gestor externo
tasks-save-reference = Guardar referencia
tasks-import-json = Importar JSON
tasks-reference-kept-only-on = La referencia solo se guarda en este equipo y no se sincroniza en línea. Los registros de Coevon son siempre los que deciden el veredicto de revisión.
tasks-task-record = Registro de la tarea
tasks-copy = Copiar
tasks-copied-what-s-shown = Se copió lo que se muestra
tasks-reading = Leyendo…
tasks-text-19 = {" "}y { $count ->
    [one] { $count } más
   *[other] { $count } más
}
tasks-default-effort = Esfuerzo predeterminado

## Kit
kit-working = Trabajando
kit-by-hand = A mano
effort-minimal = Mínimo
effort-low = Bajo
effort-medium = Medio
effort-high = Alto
effort-xhigh = Muy alto
effort-max = Máximo
kit-you-implement = Tú implementas
kit-implements = { $who } implementa
kit-you-review = tú revisas
kit-reviews = { $who } revisa
kit-job-reviews = { $job } ({ $checker }) revisa
kit-duty-sep = ,{" "}
# Words a role's name holds, to pick its icon: the back end, design or the front end, the user.
role-word-backend = backend
role-word-design = diseño
role-word-user = Usuario
# The built-in roles (assets/team.json), shown in the person's language; a project that renames one keeps its words.
team-role-backend = Backend
team-role-design = Diseño general, frontend
team-duty-backend = Backend e implementación: código de negocio, pruebas, compilaciones y, cuando la revisión se aprueba, el despliegue y su registro. No cambia el frontend ni toma decisiones de producto por el usuario. El rigor se pone en pruebas, correcciones y registros: un problema que encuentra una comprobación se corrige por defecto o se deja pasar con una marca; solo se frena donde lo enviado no se puede recuperar, y no se añaden controles «por si acaso». Tras un cambio, lo registra en el mapa con touched y record; si hay que dividir de otro modo las secciones, los pasos o las interfaces, lo dice en la nota de entrega, y el diseño general cambia la estructura del mapa.
team-duty-design = Estructura general y división en pasos (el mapa de arquitectura), frontend y documentos de traspaso para el backend; revisa cada entrega del backend, con solo dos resultados: «Aprobado» o «Devuelto, con una orden de cambio». No cambia directamente el código del backend: lo que el backend tenga que cambiar se escribe para él como orden de cambio.

## Run overlay
run-workspace = Este espacio de trabajo
run-task = Tarea «{ $named }»
run-task-2 = Una tarea
run-text = { $join }: { $text }
run-in-plan-changed = En el plan, cambiado
run-in-plan-not-changed = En el plan, sin cambiar
run-changed-outside-plan = Cambiado fuera del plan
run-workspace-2 = { $agent } · este espacio de trabajo
run-task-3 = { $agent } · tarea «{ $of }»
run-reading = Leyendo
run-waiting-for-review = Esperando revisión
run-not-passed = Fallido
run-can-t-tell = No se puede saber
run-tests-pass = Las pruebas pasan
run-tests-fail = Las pruebas fallan
run-tests-expired = Pruebas caducadas
run-running = En ejecución
run-waiting = Esperando
run-sent-back-redo = Devuelto para rehacer
run-passed-review = Revisión aprobada
run-done = Hecho
run-ran-end-no-verdict = Llegó al final, sin veredicto
run-stopped = Detenido
run-failed = Fallido
run-merged = Fusionado
run-running-2 = En ejecución
run-done-2 = Hecho
run-waiting-2 = Esperando
run-created = Creada
run-inputs-outputs = Entradas y salidas
run-what-takes-in-hands = Qué recibe y qué entrega, formatos y límites
run-invariants = Invariantes
run-conditions-must-hold-at = Condiciones que deben cumplirse siempre
run-performance-budget = Presupuesto de rendimiento
run-limits-on-time-memory = Límites de tiempo, memoria y número de llamadas
run-things-must-never-do = Cosas que nunca debe hacer
run-approved-difference = Diferencia aprobada{" "}
run-general-delivery-standard = { $key } · estándar general de entrega
run-new-step-stage = Paso nuevo { $id } (sección { $field }): { $field2 }
run-new-interface-module = Módulo de interfaz nuevo { $id }: { $field }
run-retire-step-moved = Retirar el paso { $id }, movido a { $field }
run-stage-s-handoff-becomes = El traspaso de la sección { $field } pasa a ser: { $field2 }
run-text-2 = { $flag }{ $field } { $field2 } → { $field3 }
run-text-3 = : { $label }
run-kind = Tipo { $kind }
run-group = Grupo { $group }
run-code = Código{" "}
run-modules = Módulos{" "}
run-via = Vía{" "}
run-depends-on = Depende de{" "}
run-proposal-needs-at-least = Una propuesta necesita al menos una diferencia
run-difference-has-no-key = Una diferencia no tiene clave
run-difference-key-has-spaces = La clave de diferencia { $key } tiene espacios al principio o al final
run-difference-key-used-twice = La clave de diferencia { $key } se usa dos veces
run-operation-in-change-isn = No se reconoce la operación «{ $op }» del cambio { $key }
run-change-has-content-isn = El cambio { $key } tiene contenido que no se reconoce: { $join }
run-difference-has-no-id = La diferencia { $key } no tiene id
run-difference-s-id-has = El id de la diferencia { $key } tiene espacios al principio o al final
run-difference-in-use-or = Diferencia { $key }: { $id } está en uso o retirado
run-difference-isn-t-valid = Diferencia { $key }: { $id } no es un id de sección o de paso válido
run-difference-has-no-title = La diferencia { $key } no tiene título
run-difference-has-no-what = La diferencia { $key } no tiene descripción
run-difference-new-step-needs = Diferencia { $key }: un paso nuevo necesita una ubicación de código
run-difference-isn-t-valid-2 = Diferencia { $key }: { $id } no es un id de módulo válido
run-difference-has-no-name = La diferencia { $key } no tiene nombre
run-difference-code-location-can = Diferencia { $key }: una ubicación de código no puede estar vacía
run-difference-code-location-must = Diferencia { $key }: la ubicación del código debe estar dentro de la raíz del código fuente ({ $reference })
run-difference-doesn-t-say = La diferencia { $key } no dice qué paso retirar (id)
run-difference-step-can-t = Diferencia { $key }: el paso { $id } no se puede retirar
run-difference-handoff-refers-stage = Diferencia { $key }: el traspaso se refiere a una sección que no existe
run-difference-has-no-handoff = La diferencia { $key } no tiene etiqueta de traspaso
run-difference-needs-both-ends = La diferencia { $key } necesita los dos extremos del flujo, from y to
run-difference-remove-must-be = Diferencia { $key }: remove debe ser sí o no
run-difference-unknown-kind-flow = Diferencia { $key }: tipo de flujo desconocido { $group }
run-difference-several-differences-change = Diferencia { $key }: varias diferencias cambian el mismo flujo
run-difference-depends-on-must = Diferencia { $key }: depends_on debe ser una lista de textos no vacíos
run-difference-refers-difference-doesn = La diferencia { $key } se refiere a una diferencia que no existe
run-difference-retirement-destination-doesn = Diferencia { $key }: el destino de la retirada no existe o está retirado
run-difference-via-must-be = Diferencia { $key }: via debe ser una lista de textos no vacíos
run-difference-modules-must-be = Diferencia { $key }: modules debe ser una lista de textos no vacíos
run-difference-refers-interface-module = La diferencia { $key } se refiere a un módulo de interfaz que no existe
run-difference-flow-refers-something = Diferencia { $key }: el flujo se refiere a algo que no existe o está retirado
run-difference-flow-remove-doesn = Diferencia { $key }: el flujo que se quiere quitar no existe
run-remove = Quitar{" "}
run-add = Añadir{" "}
run-loop = bucle
run-jump = salto

panels-step-by-step-review = Revisión paso a paso

## Run panels
panels-agent-says = { $agent } (según el agente)
panels-asked = { $who } preguntó · { $join }
panels-task = {" "}· tarea «{ $of }»
panels-or-write-your-own = O escribe tu propia respuesta
panels-write-answer = Escribir una respuesta
panels-answer-write-into-map = Responder y escribirlo en el historial del mapa
panels-you-picked-option-also = Elegiste una opción y además escribiste una respuesta; se usa tu respuesta. Vacía el cuadro para usar la opción.
panels-pick-option-first-or = Elige primero una opción o escribe tu propia respuesta.
panels-open-map-first = Abre primero un mapa.
panels-writing-map-history = Escribiendo en el historial del mapa…
panels-map-history = el historial del mapa
panels-map-history-task = el historial del mapa de la tarea «{ $of }»
panels-written-from-now-on =
    Escrito en { $where }: { $answer }
    A partir de ahora esta decisión aparece al consultar { $join } con where, y en cualquier repetición.
panels-not-written-map = No se escribió en el mapa:{" "}
panels-edit-as-form = Editar como formulario
panels-edit-json = Editar JSON
panels-difference-key-key = Clave de la diferencia (key)
panels-keys-differences-depends-on = Claves de las diferencias de las que depende (opcional, una por línea)
panels-stage-stage = Sección (stage)
panels-step-id-id = Id del paso (id)
panels-title-title = Título (title)
panels-what-does-what = Qué hace (what)
panels-code-locations-one-per = Ubicaciones del código (una por línea)
panels-modules-involved-optional-one = Módulos implicados (opcional, uno por línea)
panels-module-id-id = Id del módulo (id)
panels-name-name = Nombre (name)
panels-kind-optional-kind = Tipo (opcional, kind)
panels-group-optional-group = Grupo (opcional, group)
panels-what-does-optional-what = Qué hace (opcional, what)
panels-code-locations-optional-one = Ubicaciones del código (opcional, una por línea)
panels-via-modules-optional-one = Módulos intermedios (opcional, uno por línea)
panels-step-id-retire-id = Id del paso que se retira (id)
panels-moved-destination = Movido a (destination)
panels-kind-flow-group = Tipo de flujo (group)
panels-from-from = Desde (from)
panels-text = Hasta (to)
panels-label-label = Etiqueta (label)
panels-remove-existing-flow-remove = Quitar el flujo existente (remove)
panels-entry-empty = Esta entrada está vacía
panels-entry-has-undefined-operation = Esta entrada tiene una operación no definida o campos especiales; sigue editándola como JSON.
panels-json-can-t-be = No se puede leer el JSON; corrígelo antes de volver al formulario: { $message }
panels-use-entry = Usar esta entrada
panels-entry-can-t-be = No se puede leer esta entrada, así que no cambió nada: { $message }
panels-map-difference-proposal = Propuesta de diferencias del mapa { $name }
panels-version = {" "}· versión { $version }
panels-submitted-on = { $who } la envió · en { $join }
panels-approve = Aprobar
panels-reject = Rechazar
panels-restore-original-proposal = Restaurar la propuesta original
panels-reading-map-proposal-s = Leyendo el mapa de la tarea de la propuesta…
panels-can-t-approve = No se puede aprobar:{" "}
panels-every-difference-has-been = Se borraron todas las diferencias; elige Restaurar la propuesta original o Rechazar.
panels-text-2 = { $key }  { $describe }
panels-edit = Editar
panels-delete = Borrar
panels-edit-entry = Editar esta entrada
panels-take-entry-out-proposal = Sacar esta entrada de la propuesta
panels-entry-edited-dashed-lines = Entrada { $index } editada y líneas discontinuas del mapa actualizadas; la aprobación usa el contenido editado.
panels-entry = Entrada { $index }: { $err }
panels-one-entry-taken-out = Se sacó una entrada y se actualizaron las líneas discontinuas del mapa; la aprobación no la incluye.
panels-approving = Aprobando…
panels-rejecting = Rechazando…
panels-sent-waiting-for-result = Enviado; esperando el resultado…
panels-not-sent-what-you = No se envió; lo que rellenaste sigue aquí.
panels-approved-proposal-added-do = Propuesta { $name } aprobada ({ $count ->
    [one] { $count } entrada
   *[other] { $count } entradas
}) y añadida a la lista de pendientes; la revisión comprueba que se llevó a cabo cada una.
panels-rejected-proposal-version-won = Propuesta { $name } rechazada; esta versión no irá a la lista de pendientes.
panels-not-approved = No se aprobó:{" "}
panels-not-rejected = No se rechazó:{" "}
panels-can-t-read-map = No se puede leer el mapa de la tarea de la propuesta:{" "}
panels-proposal-s-original-content = Se restauró el contenido original de la propuesta, y también las líneas discontinuas del mapa.
panels-log = Registro
panels-call-trace = Traza de llamadas
panels-serial = Puerto serie
panels-can-capture = Captura CAN
panels-write-file-path-first = Escribe primero la ruta del archivo.
panels-file-must-be-in = El archivo debe estar en el espacio de trabajo { $repo }.
panels-path-can-t-contain = La ruta no puede contener «..».
panels-no-evidence-attached-yet = Aún no hay evidencias adjuntas.
panels-from = De { $who }
panels-not-known-which-commit = {" "}· no se sabe a qué commit corresponde
panels-attach-evidence-file = Adjuntar un archivo de evidencia
panels-file-in-workspace-such = Un archivo del espacio de trabajo, como logs/run.log
panels-kind = Tipo
panels-attach = Adjuntar
panels-map-no-longer-has = El mapa ya no tiene el módulo { $module }.
panels-attaching = Adjuntando…
panels-attached-refreshing-evidence-list = Adjuntado a { $module }; actualizando la lista de evidencias.
panels-not-attached = No se adjuntó:{" "}
panels-text-3 = { $count ->
    [one] { $count } punto aprobado.
   *[other] Los { $count } puntos aprobados.
}
panels-items-didn-t-pass = { $failed } de { $count } puntos no se aprobaron o no se pudieron juzgar, así que esta entrega no está aprobada del todo
panels-steps-didn-t-pass = ; los pasos no aprobados se marcan en rojo en el mapa y en el flujo.
panels-content-changed = Contenido cambiado
panels-moved = Movido
panels-can-t-be-found = No se encuentra
panels-ambiguous-needs-confirming = Ambiguo, hay que confirmarlo
panels-needs-another-check = Hay que volver a comprobarlo
panels-out-scope = Fuera de alcance
panels-map-changes = Cambios del mapa
panels-check-again = Comprobar otra vez
panels-work-out-again-from = Volver a calcularlo con el código actual del worktree de la tarea
panels-task-s-map-compared = El mapa de esta tarea, comparado con la asignación
panels-code-locations-all-still = Las ubicaciones del código siguen coincidiendo todas.
panels-changed-code-locations = Ubicaciones del código cambiadas ({ $count })
panels-implementation-changed = Cambió la implementación
panels-signature-changed = Cambió la firma
panels-calls-changed = Cambiaron las llamadas
panels-moved-2 = Movido
panels-text-4 = { $ownerId }{ $anchorId }  { $anchorStatus }
panels-steps-modules-changed = Pasos y módulos cambiados:{" "}
panels-out-scope-these-files = Fuera de alcance: estos archivos están fuera del conjunto permitido — { $join }
panels-no-new-functions-off = No hay funciones nuevas fuera del mapa.
panels-new-functions-off-map = Funciones nuevas fuera del mapa ({ $count })
panels-into-step = A un paso…
panels-write-function-into-chosen = Escribir esta función en las ubicaciones del código del paso elegido (en el mapa de la tarea, se fusiona con la entrega)
panels-not-part-flow = No es parte del flujo
panels-mark-as-not-part = Marcar como no parte del flujo: los siguientes cambios del mapa y touched dejarán de mostrarla
panels-marking-as-not-part = Marcando { $code } como no parte del flujo…
panels-adding = Añadiendo { $code } a { $step }…
panels-marked-as-not-part = Marcado como no parte del flujo: { $code }. Los siguientes cambios del mapa y touched dejarán de mostrarlo.
panels-added-s-in-task = Añadido a { $step }: { $code }. Está en el mapa de la tarea y se fusiona con la entrega.
panels-not-written-task-s = No se escribió en el mapa de la tarea:{" "}
panels-checking-task-worktree = Comprobando el worktree de la tarea…
panels-couldn-t-read-map = No se pudieron leer los cambios del mapa:{" "}

## Chat
chat-ask = Preguntar
chat-technical-plan = Plan técnico
chat-requirement = Requisito
chat-show-every-conversation-in = Mostrar todas las conversaciones de este proyecto
chat-new-conversation = Nueva conversación
chat-message-draft = Borrador del mensaje
chat-add-project-file-or = Añadir un archivo del proyecto (o escribe @ruta)
chat-open-commands-or-type = Abrir comandos (o escribe / en un borrador vacío)
chat-see-what-will-be = Ver qué se enviará
chat-what-agent-gets-time = Lo que recibe el agente esta vez
chat-send = Enviar
chat-send-read-only-ctrl = Enviar en solo lectura (Ctrl+Intro)
chat-stop = Detener
chat-conversation = Conversación
chat-say-how-plan-should = Di cómo debe cambiar el plan
chat-ask-about-project-answers = Pregunta sobre este proyecto; las respuestas son de solo lectura y no cambian archivos
chat-say-how-you-d = Di cómo te gustaría cambiarlo y obtén un plan técnico
chat-in-your-own-words = Con tus palabras: quién necesita conseguir qué
chat-text = { $providerName } · { $c } · { $effortName }
chat-choose-model = { $providerName } elige un modelo · { $effortName }
chat-model-settings = Configuración del modelo: { $full }
chat-choose-read-only-agent = Elegir el agente de solo lectura, el modelo y el esfuerzo de razonamiento
chat-neighbors = Vecinos
chat-past-decisions = Decisiones anteriores
chat-file = Archivo
chat-other = Otros
chat-what-agent-gets-time-2 = Lo que recibe el agente esta vez: { $count ->
    [one] { $count } elemento
   *[other] { $count } elementos
}, { $size }
chat-gets-what-s-listed = { $who } recibe lo que aparece abajo y esta conversación. También puede leer archivos de este repositorio, pero no cambiarlos.
chat-gets-only-what-s = { $who } recibe solo lo que aparece abajo y esta conversación; no puede leer archivos ni ejecutar comandos.
chat-once-you-pick-steps = Cuando elijas pasos o archivos, cada uno aparece aquí con su tamaño.
chat-looks-like-secret = Parece un secreto
chat-no-steps-or-files = No hay pasos ni archivos seleccionados.
chat-in-all-limit-over = { $size } en total, límite { $size2 }. Si se pasa del límite no se recorta nada; no se envía.
chat-message-body-draft-last = El cuerpo del mensaje es el borrador y las últimas cuatro rondas de esta conversación; al revisar un plan se añade la versión anterior; un requisito añade los roles disponibles y los ids y nombres del mapa.
chat-attachment-looks-like-holds = Un adjunto parece contener un secreto
chat-has-what-looks-like = { $join } tiene lo que parece una clave o contraseña. Una vez enviado a un agente no se puede recuperar. ¿Enviar de todos modos?
chat-send-anyway = Enviar de todos modos
chat-start-new-conversation = ¿Empezar una conversación nueva?
chat-reply-being-written-will = La respuesta que se está escribiendo se detendrá. Se conservan la conversación anterior y cualquier borrador sin enviar.
chat-stop-start = Detener y empezar
chat-remove-from-context = Quitar { $step } del contexto
chat-remove-file = Quitar el archivo { $file }
chat-add-selected-steps-context = Añadir los pasos seleccionados al contexto
chat-revising-current-plan-write = Revisando el plan actual; escribe tus comentarios.
chat-cancel-feedback = Cancelar comentarios
chat-path-within-project = Ruta dentro del proyecto
chat-project-file = Archivo del proyecto
chat-pick-file-map-knows = Elige un archivo que conozca el mapa o escribe otra ruta del proyecto.
chat-read-only-agent = Agente de solo lectura
chat-model = Modelo
chat-refresh-models = Actualizar modelos
chat-waiting-for-reply = Esperando una respuesta
chat-ask-about-project = Pregunta sobre este proyecto
chat-answers-look-only-at = Las respuestas solo usan lo que les proporcionas y no modifican ningún archivo.
chat-see-plan-first-then = Mira primero el plan y luego decide si cambiar
chat-pick-steps-add-them = Elige pasos y añádelos al contexto; un plan puede ir directamente a la lista de pendientes.
chat-start-from-business-goal = Empieza por el objetivo de negocio
chat-you-ll-see-goal = Primero verás el objetivo, el flujo y las condiciones de aceptación. No se asigna nada hasta que confirmes.
chat-earlier = Anteriores
chat-later = Posteriores
chat-asked-for = Se pidió { $requested }
chat-dispatched = Asignado
chat-text-2 = { $name } { $state }{ $task }
chat-model-service-says-round = El servicio del modelo dice que esta ronda usó este modelo
chat-chose = Se eligió { $requested }
chat-model-service-didn-t = El servicio del modelo no dijo qué modelo usó; este es el que elegiste
chat-not-finished = Sin terminar
chat-version = { $t } · versión { $version }
chat-copy-original-text = Copiar el texto original
chat-original-text-copied = Texto original copiado
chat-business-goal = Objetivo de negocio
chat-how-people-will-use = Cómo lo usará la gente
chat-what-counts-as-done = Qué cuenta como terminado
chat-past-versions-are-for = Las versiones anteriores son solo de consulta.
chat-round-s-usage = Uso de esta ronda: { $line }
chat-give-feedback = Comentar
chat-move-do = Pasar a pendientes
chat-plan-has-no-work = Este plan no tiene elementos de trabajo asignados a roles, así que no hay nada que pasar a pendientes.
chat-technical-breakdown = Desglose técnico
chat-alternatives = Alternativas
chat-differences-between-versions = Diferencias entre versiones
chat-what-was-sent = Lo que se envió
chat-requested-model = Modelo pedido { $requested } · { $t }
chat-selected-steps = Pasos elegidos{"  "}
chat-attachments = Adjuntos{"  "}
chat-run-evidence = Evidencias de ejecución
chat-records-looked-at = Registros consultados
chat-find-on-map = Buscar { $id } en el mapa
chat-item-isn-t-tied = Este elemento aún no está ligado a ningún paso del mapa.
chat-after-adding-do-list = Después de añadirlo a pendientes, indica los archivos que puede cambiar.
chat-add-only-item-do = Añadir solo este elemento a pendientes
chat-version-same = Esta versión es igual.
chat-choose-model-2 = Elige un modelo
chat-default-reasoning-effort = Esfuerzo de razonamiento predeterminado
chat-current-plan = Plan actual
chat-past-plan = Plan anterior
chat-effort = Esfuerzo { $name }

## Map layout
layout-main-path = Ruta principal
layout-off-main-path = Fuera de la ruta principal
layout-interface-modules = Módulos de interfaz
layout-used-by-no-step = Ningún paso lo usa

## Map
graph-exit = Salida
graph-text = { $kind }: { $label }
graph-used-by = { $name } ({ $kind })
    {""}{ $what }
    Lo usan { $count ->
    [one] { $count } paso
   *[other] { $count } pasos
}
graph-run-evidence-attached-see = 
    {""}{ $evidenceCount ->
    [one] { $evidenceCount } evidencia de ejecución adjunta
   *[other] { $evidenceCount } evidencias de ejecución adjuntas
}; míralas en el panel de propiedades o en la página Interfaces
graph-draft-worked-out-from =
    {""}
    Borrador: deducido del código, aún sin revisar
graph-click-select-whole-stage =
    {""}
    Haz clic para seleccionar toda la sección
graph-state = Estado:{" "}
graph-review = Revisión { $resultLabel }: { $checkLabel } · { $reason }
graph-not-passed-in-all = {" "}({ $failedCount } no aprobados en total)
graph-code-changed-so-old = : el código cambió, así que los resultados anteriores no cuentan como aprobados
graph-click-question-mark-answer = { $count ->
    [one] { $count } pregunta abierta
   *[other] { $count } preguntas abiertas
}; haz clic en el signo de interrogación para responder
graph-link = Enlace
graph-text-2 = { $laneLabel } · { $count ->
    [one] { $count } paso
   *[other] { $count } pasos
}
graph-parallel = {" "}· en paralelo
graph-draft-not-reviewed-yet = {" "}· borrador, aún sin revisar
graph-progress = Avance:{" "}
graph-progress-agent-says = Avance (según el agente):{" "}
graph-step-has-uncommitted-changes = Este paso tiene cambios sin commit en el espacio de trabajo; haz clic para ver qué funciones cambiaron
graph-changed = Cambiado
graph-click-answer = { $id } · { $count ->
    [one] { $count } pregunta abierta
   *[other] { $count } preguntas abiertas
}; haz clic para responder
graph-expired = Desactualizado
graph-open-questions = { $id } { $title } · preguntas abiertas
graph-map-difference-proposal-waiting = Propuesta de diferencias del mapa pendiente de aprobación { $name }
graph-version = {" "}· versión { $ver }
graph-with-unapproved-edits = {" "}(con ediciones sin aprobar)
graph-submitted-by = Enviada por { $who }
graph-fix-before-can-be = { $issues ->
    [one] { $issues } problema
   *[other] { $issues } problemas
} que corregir antes de aprobarla; haz clic para ver por qué
graph-click-edit-approve-or = Haz clic para editar, aprobar o rechazar
graph-new-step-invalid-stage = Paso nuevo (sección no válida)
graph-new-interface = Interfaz nueva { $id }
graph-retired-moved = Retirado, movido a { $field }
graph-handoff-becomes = El traspaso pasa a ser: { $field }
graph-new-loop = Bucle nuevo
graph-new-jump = Salto nuevo
graph-text-3 = :{" "}
graph-via = {" "}· vía { $short }
graph-shared = {" "}· compartida, { $used ->
    [one] { $used } paso
   *[other] { $used } pasos
}
graph-text-4 = {" "}· { $used ->
    [one] { $used } paso
   *[other] { $used } pasos
}
graph-receive-read = Recibe / lee
graph-write = Escribe
graph-call = Llama
graph-configure = Configura
graph-changed-2 = Cambiado
graph-not-passed = No aprobado
graph-waiting-for-you = Esperándote
graph-not-dispatched-yet = Aún sin asignar
graph-not-finished = Sin terminar
graph-reverted = Revertido
graph-state-unknown = Estado desconocido
graph-requirement = Requisito: { $goal }
graph-version-2 = versión { $version }
graph-step-also-part = Este paso también forma parte de { $more ->
    [one] { $more } requisito más
   *[other] { $more } requisitos más
}
graph-click-see-step-s =
    {""}
    Haz clic para ver el historial de este paso
graph-open-questions-2 = Preguntas abiertas
graph-claimed-agent-says = Reclamado (según el agente)
graph-proposals-waiting-for-approval = Propuestas pendientes de aprobación
graph-preview-reach = Vista previa del alcance
graph-only-outside-agents-in = Solo agentes externos de este espacio de trabajo
graph-only-task = Solo la tarea «{ $named }»
graph-only-one-task = Solo una tarea
graph-requirement-2 = Requisito:{" "}

## Main window
main-search = Buscar
main-clear-search-trace-selection = Borrar la búsqueda, el seguimiento y la selección
main-map-flow-interfaces-do = Mapa, flujo, interfaces, pendientes, cambios; con el flujo estricto, también tareas
main-repo-group-s-repositories = Los repositorios del grupo, por número
main-find-in-repo-group = Buscar en el grupo de repositorios: secciones, pasos e interfaces de todos los repositorios
main-back-previous-or-next = Volver al mapa abierto anterior o siguiente, también entre repositorios; al estar dentro, subir un nivel
main-move-between-steps = Moverse entre pasos
main-open-or-close-current = Abrir o cerrar las pestañas de la página actual
main-shift-arrow-keys-shift = Mayús+flechas / Mayús+clic
main-select-run-flow = Seleccionar un tramo del flujo
main-ctrl-click-ctrl-space = Ctrl+clic / Ctrl+Espacio
main-add-selection-one-at = Añadir a la selección de uno en uno
main-select-whole-stage = Seleccionar toda la sección
main-trace-downstream-upstream = Seguir aguas abajo / aguas arriba
main-add-do-list-in = Añadir a pendientes; en el chat, enviar
main-copy-ticked-do-items = Copiar los pendientes marcados
main-show-or-hide-right = Mostrar u ocultar el panel derecho
main-open-another-map = Abrir otro mapa
main-read-map-again = Volver a leer el mapa
main-move-between-search-content = Moverse entre la búsqueda, el contenido y el panel derecho
main-shift-f10-menu-key = Mayús+F10 / tecla Menú
main-context-menu = Menú contextual
main-map-drag-wheel = Mapa: arrastrar / rueda
main-pan-shift-wheel-sideways = Desplazar (Mayús+rueda en horizontal)
main-map-ctrl-wheel-0 = Mapa: Ctrl+rueda, + / -, 0
main-zoom-fit-window = Zoom, ajustar a la ventana
main-map-double-click-empty = Mapa: doble clic en un espacio vacío
main-fit-window = Ajustar a la ventana
main-zoom-fit-window-2 = Zoom { $text }, ajustar a la ventana
main-reading-again-failed-so = Falló la nueva lectura, así que sigue lo que se mostraba antes: { $message }
main-map-updated = Mapa actualizado el { $version }
main-map-version = Versión del mapa { $version }
main-match-code = ⚠ { $count ->
    [one] { $count } lugar no coincide
   *[other] { $count } lugares no coinciden
} con el código
main-map-file-changed-was = El archivo del mapa cambió y se volvió a leer.
main-pick-folder-with-code = Elige la carpeta del código
main-see-sample-project = Ver el proyecto de ejemplo
main-open-map-file-kept = Abrir un archivo de mapa guardado aparte…
main-start-from-project = Empezar desde un proyecto
main-pick-folder-with-code-2 = Elige la carpeta del código: se abre su mapa si tiene uno; si no, se hace un borrador a partir del código, sin modelo, para que lo revises.
main-map-can-t-be = No se puede abrir este mapa
main-file-wasn-t-changed = El archivo no se cambió. Corrígelo y elige Volver a leer, o abre otro proyecto.
main-open-another-project = Abrir otro proyecto…
main-project = Proyecto: { $folderName }
main-copy-map-file-s = Copiar la ubicación del archivo del mapa
main-map-file-location-copied = Ubicación del archivo del mapa copiada
main-reason = Motivo: { $problem }
main-text = { $traceName } { $count }
main-no = Sin { $traceName }
main-text-2 = { $count ->
    [one] { $count } coincidencia
   *[other] { $count } coincidencias
}
main-no-2 = { $join }{ $sel }: sin { $traceName }.
main-copied-change-order-for = Se copió la orden de cambio de { $label }; pégala a tu agente.
main-file-not-found = No se encuentra el archivo: { $path }
main-can-t-open = No se puede abrir: { $message }
main-trace-downstream = Seguir aguas abajo
main-trace-upstream = Seguir aguas arriba
main-add-do-list = Añadir a pendientes
main-copy-ids = Copiar ids
main-copied = Copiado: { $label }
main-how-use = Cómo usarlo…
main-add-new-project = Añadir a un proyecto nuevo…
main-open-code = Abrir código
main-show-in-flow = Mostrar en el flujo
main-show-on-map = Mostrar en el mapa
main-show-in-interfaces = Mostrar en Interfaces
main-select-use = Seleccionar { $count ->
    [one] el paso que la usa
   *[other] los { $count } pasos que la usan
}
main-code-repository =
    { $label }
    Repositorio de código { $repo }
main-others = {" "}y otros

## Interfaces
modules-text = { $name }, { $kind }
modules-run-evidence-latest = Evidencias de ejecución: { $count ->
    [one] { $count } evidencia
   *[other] { $count } evidencias
} · la última { $formatLabel } { $time }
modules-run-evidence = { $title } ({ $id }) · evidencias de ejecución ({ $count ->
    [one] { $count } evidencia
   *[other] { $count } evidencias
})
modules-pick-module-in-list = Elige primero un módulo de la lista y luego mira o adjunta evidencias.
modules-run-evidence-kept-by = Evidencias de ejecución de { $title } ({ $id }): se guardan por fecha y por el commit al que corresponden; abre una para ver su texto.
modules-module-run-evidence = Evidencias de ejecución del módulo
modules-text-2 = { $count ->
    [one] { $count } pin
   *[other] { $count } pines
}
modules-interrupts = Interrupciones { $join }
modules-dma = DMA { $join }
modules-via = Vía { $join }
modules-text-3 = { $count ->
    [one] { $count } paso
   *[other] { $count } pasos
}: { $join }{ $users }
modules-id-required = ID (obligatorio)
modules-for-example-uart-debug = Por ejemplo, uart-debug, payment-api
modules-module-id-required = ID del módulo, obligatorio
modules-name-required = Nombre (obligatorio)
modules-for-example-debug-serial = Por ejemplo, puerto serie de depuración, API de pagos
modules-module-name-required = Nombre del módulo, obligatorio
modules-kind-optional = Tipo (opcional)
modules-for-example-serial-port = Por ejemplo, puerto serie, servicio API, base de datos
modules-module-kind-optional = Tipo del módulo, opcional
modules-group-optional = Grupo (opcional)
modules-for-example-leave-empty = Por ejemplo, { $join }; déjalo vacío para «Otros»
modules-leave-empty-for-other = Déjalo vacío para «Otros»
modules-module-group-optional = Grupo del módulo, opcional
modules-what-does-optional = Qué hace (opcional)
modules-what-module-offers-who = Qué ofrece este módulo y quién lo usa
modules-module-description-optional = Descripción del módulo, opcional
modules-code-locations-optional-one = Ubicaciones del código, opcional: una ruta por línea, relativa a la raíz del código del mapa, o archivo:símbolo
modules-paths-relative-map-s = Rutas relativas a la raíz del código del mapa (en este mapa, la raíz del repositorio), escritas como archivo o archivo:símbolo.
modules-paths-relative-map-s-2 = Rutas relativas a la raíz del código del mapa { $root }/, escritas como archivo o archivo:símbolo; drivers/uart.c significa { $root }/drivers/uart.c.
modules-related-steps-optional = Pasos relacionados (opcional)
modules-related-steps-pick-any = Pasos relacionados; elige los que quieras
modules-related-steps-optional-picked = Pasos relacionados (opcional, { $count } elegidos)
modules-map-has-no-steps = El mapa aún no tiene pasos.
modules-add-module = Añadir módulo
modules-add = Añadir
modules-adding = Añadiendo…
modules-map-s-open-has = El mapa abierto cambió, así que este formulario ya no escribirá nada. Ciérralo y vuelve a añadirlo en el mapa nuevo.
modules-enter-module-id = Escribe el ID del módulo.
modules-module-id-can-t = El ID del módulo no puede tener espacios.
modules-map-already-has-module = El mapa ya tiene un módulo o paso con el ID { $id }; elige otro.
modules-enter-module-name = Escribe el nombre del módulo.
modules-code-locations-must-be = Las ubicaciones del código deben ser rutas relativas a la raíz del código del mapa, no absolutas ni con ..: { $trim }
modules-not-added = No se añadió: { $message }

## Drill
drill-lines-are-calls-worked = Las líneas son llamadas deducidas del código; nadie las ha revisado.
drill-where-you-are = Dónde estás
drill-reading-code-again = {" "}· volviendo a leer el código
drill-couldn-t-read-level = No se pudo leer este nivel
drill-try-again = Reintentar
drill-reading-code = Leyendo el código…
drill-first-time-takes-few = La primera vez tarda unos segundos; después, moverse entre niveles es inmediato.
drill-text = { $join } · { $at }
drill-agent-changing = Un agente la está cambiando
drill-function = Función { $shortName }, { $where }
drill-text-2 = , { $changed }
drill-enter-see-what-calls = . Entra para ver a qué llama
drill-lines =
    { $str }
    { $str2 } líneas { $int }–{ $int2 }
drill-uses-interfaces =
    {""}
    Usa las interfaces: { $modules }
drill-text-3 = { $str }  { $where }
drill-enter = Entrar en { $str }
drill-lines-are-calls-worked-2 = Las líneas son llamadas deducidas del código; nadie las ha revisado
drill-glow-agent-changing = Halo: un agente la está cambiando
drill-green-frame-uncommitted-changes = Marco verde: cambios sin commit
drill-no-functions-found = No se encontraron funciones
drill-worked-out-from-code = { $n ->
    [one] { $n } función
   *[other] { $n } funciones
} · deducido del código
drill-from = Desde { $id }
drill-previous-step-enter = Paso anterior { $id } { $title }; entrar
drill-text-4 = Hacia { $id }
drill-next-step-enter = Paso siguiente { $id } { $title }; entrar
drill-whole-file = Archivo completo · { $int ->
    [one] { $int } función
   *[other] { $int } funciones
}
drill-file-enter = Archivo { $fileName }, { $int ->
    [one] { $int } función
   *[other] { $int } funciones
}; entrar
drill-function-can-t-be = Esta función no se encuentra en el código
drill-function-can-t-be-2 = { $title }: esta función no se encuentra en el código; hay que actualizar este lugar del mapa
drill-with-name = { $title }: { $count } con este nombre
drill-functions-are-named-pick = Hay { $count } funciones llamadas { $title }; elige una para entrar
drill-text-5 = { $count ->
    [one] { $count } función
   *[other] { $count } funciones
}
drill-text-6 = { $files ->
    [one] { $files } archivo
   *[other] { $files } archivos
}
drill-step-has-no-code = Este paso no tiene ubicación de código
drill-worked-out-from-code-2 = {" "}· deducido del código
drill-more-not-drawn = ; { $more } más sin dibujar
drill-stage-has-not-drawn = Esta sección tiene { $more ->
    [one] { $more } función más sin dibujar
   *[other] { $more } funciones más sin dibujar
}; entra en uno de sus pasos para ver todas sus funciones.
drill-file-has-not-drawn = Este archivo tiene { $more ->
    [one] { $more } función más sin dibujar
   *[other] { $more } funciones más sin dibujar
}; puedes llegar a ellas desde las funciones que las llaman.
drill-step-has-no-code-2 = Este paso no tiene ubicación de código hasta el nivel de función.
drill-no-step-uses-yet = Ningún paso la usa aún
drill-used-by-worked-out = La usan { $list ->
    [one] { $list } paso
   *[other] { $list } pasos
} · { $total ->
    [one] { $total } función
   *[other] { $total } funciones
} · deducido del código
drill-calls = La llaman
drill-common = Comunes: { $names }{ $common }
drill-called-from-many-places = { $count ->
    [one] { $count } función común a la que llama
   *[other] { $count } funciones comunes a las que llama
}: se llaman desde muchos sitios, así que se pliegan. Ábrelo para elegir una y entrar
drill-calls-2 = Llama a
drill-library-functions-or-code = { $outside ->
    [one] { $outside } llamada más va
   *[other] { $outside } llamadas más van
} a funciones de biblioteca o a código fuera de este proyecto, sin dibujar.
drill-who-calls = Quién la llama
drill-nobody-found-calling = No se encontró a nadie que la llame
drill-what-calls = A qué llama
drill-calls-no-function-in = No llama a ninguna función de este proyecto
drill-uses = Usa { $name }
drill-enter-interface-see-functions = Entrar en la interfaz { $name } para ver las funciones que la usan
drill-function-has-no-recorded = Esta función no tiene llamadas registradas; solo se puede ver su código.
drill-code-only-no-calls = Solo código, sin llamadas
drill-called-from-calls-worked = Llamada desde { $callerCount ->
    [one] { $callerCount } lugar
   *[other] { $callerCount } lugares
} · llama a { $calleeCount } · deducido del código
drill-tests = Pruebas · { $count }
drill-folded-open-pick-one = { $count ->
    [one] { $count } prueba
   *[other] { $count } pruebas
} ({ $verb }), plegadas. Ábrelo para elegir una y entrar
drill-or = {" "}o{" "}
drill-maybe = Quizá { $names }
drill-function-may-be-code = La función ({ $verb }) puede ser { $names }; el código tiene varias con este nombre, elige una para entrar
drill-more-not-drawn-2 = { $more } más sin dibujar.
drill-brief-more = { $more } más
drill-evidence = Evidencia de llamadas · { $count }
drill-unverified = Se excluyeron { $count } coincidencias sin verificar
drill-rust-module = La ruta del módulo apunta a esta definición. Se añadió la llamada.
drill-rust-macro = Aquí se usa una macro con ese nombre. No se pudo confirmar una llamada a la función.
drill-rust-method = Es un método de un objeto. Una función independiente del mismo nombre puede no tener relación.
drill-cross-language = Los lenguajes son distintos. No se confirmó un enlace entre ellos.
drill-call-site = Ver dónde se llama
drill-definition = Ver definición
drill-brief-outside-calls = { $outside ->
    [one] { $outside } llamada a una biblioteca o a código externo
   *[other] { $outside } llamadas a bibliotecas o a código externo
    }
drill-more = {" "}y { $count } más

## Dispatch review
review-back-do = Volver a pendientes
review-dispatch-review-sheet = Hoja de revisión de la asignación
review-branch = { $count ->
    [one] { $count } pendiente
   *[other] { $count } pendientes
} · { $count2 ->
    [one] { $count2 } rol
   *[other] { $count2 } roles
} · rama { $branch }
review-checking-permissions-on-computer = Comprobando permisos en este equipo…
review-check-again = Comprobar otra vez
review-confirm-create-tasks = Confirmar y crear tareas
review-limits-for-each-round = Límites de cada ronda
review-what-happens-at-limit = ¿Qué pasa al llegar a un límite?
review-when-one-reached-round = Cuando se alcanza uno, la ronda se detiene y vuelve a ti: dar otra ronda, revisarla tal como está o detenerla. Déjalo vacío para no tener límite. Cada agente cuenta acciones y minutos.
review-deal-with-first = { $count ->
    [one] { $count } problema
   *[other] { $count } problemas
} que resolver primero
review-checking-permissions-on-computer-2 = Comprobando permisos en este equipo
review-step-sends-no-model = Este paso no envía ninguna petición al modelo.
review-permission-check-passed-on = Comprobación de permisos superada en este equipo
review-freezing-only-creates-separate = Congelar solo crea worktrees separados y no inicia ningún modelo. Tú inicias la implementación y la revisión en Tareas.
review-scope-complete = El alcance está completo
review-checking-permissions-on-computer-3 = A continuación se comprueban los permisos en este equipo; este paso no envía ninguna petición al modelo.
review-items-picked = Elementos elegidos
review-agent-can-t-implement = Este agente no puede implementar
review-how-review-works = Cómo funciona la revisión
review-implementing-agent = Agente que implementa
review-how-s-reviewed = Cómo se revisa
review-review-model = Modelo de revisión
review-review-effort = Esfuerzo de revisión
review-who-reviews = Quién revisa
review-you = Tú
review-reviewing-role = { $name }: rol que revisa
review-choose-or-type-model = Elige o escribe un modelo
review-order = Secuencia
review-what-s-sent = Lo que se envía
review-role-may-change-only = Este rol solo puede cambiar los archivos marcados; salirse de ellos lo detienen las líneas rojas.
review-no-files-pick-go = No hay archivos que elegir. Vuelve a pendientes y añade los archivos que este elemento puede cambiar.
review-no-required-tests-add = No hay pruebas obligatorias. Añádelas aquí si hace falta; los comandos se configuran en Tareas.
review-test-name-for-example = Nombre de la prueba, por ejemplo billing-check
review-add-required-test = { $name }: añadir una prueba obligatoria
review-only-one-role-so = Solo hay un rol, así que no hay orden que definir.
review-once-ticked-role-starts = Una vez marcado, este rol solo empieza cuando ese otro rol haya entregado.
review-implementation = Implementación · { $provider } · { $model }
review-at-start-gets-work = Al empezar recibe: el trabajo, los archivos que puede cambiar, su rol, los pasos y la nota de entrega de la fase anterior. Solo cambia cosas dentro del worktree propio de esta tarea.
review-see-implementation-prompt-will = Ver el prompt de implementación que se congelará
review-copy-prompt = Copiar prompt
review-prompt-copied = Prompt copiado
review-review-by-hand = Revisión · a mano
review-you-look-at-delivery = Tú miras la nota de entrega, los cambios y los resultados de las pruebas obligatorias en este equipo. No se envía nada a un modelo.
review-review = Revisión · { $provider } · { $reviewModel }
review-at-review-gets-phase = En la revisión recibe: el objetivo de la fase, los pasos, el código, la nota de entrega y los resultados de las pruebas obligatorias.
review-looks-at-code-directly = Mira el código directamente: Codex lee el código actual; antes de empezar, el servicio en segundo plano ha confirmado que no puede cambiar nada.
review-sees-only-what-s = Solo ve lo que se envía: además el objetivo de negocio, los archivos que puede cambiar y los cambios reales (incluidos los cambios de mapa elegidos); no puede abrir la carpeta del código.

## Map entry
entry-repository-already-has-map = Este repositorio ya tiene un mapa; está abierto.
entry-read-code-draft-map = Leer el código y hacer un borrador de mapa
entry-open-map = Abrir el mapa
entry-make-map-for-repository = Hacer un mapa del repositorio
entry-repository-reads-code-only = Repositorio: { $repo }. Solo lee el código y no llama a ningún modelo; el mapa se guarda en la carpeta de datos de Coevon y no se escribe nada en el repositorio.
entry-another-dialog-still-open = Hay otro cuadro de diálogo abierto; ciérralo y luego haz el mapa.
entry-text = { $names }…
entry-something-unexpected-happened-didn = Pasó algo inesperado y no terminó. El motivo está en el registro.
entry-background-service-isn-t = El servicio en segundo plano no está conectado, así que ahora no se puede hacer ningún mapa. Vuelve a intentarlo cuando se reconecte.
entry-stopped-no-map-was = Detenido; no se hizo ningún mapa.
entry-stopping = Deteniendo…
entry-stopped-word = Detenido
entry-read-again = Volver a leer
entry-stage-now = { $stage } · { $time }
entry-stage-listing = Haciendo la lista de archivos
entry-stage-reading = Leyendo el código
entry-stage-unreadable = Buscando el archivo que no se puede leer
entry-stage-relating = Reuniendo funciones y llamadas
entry-stage-drafting = Haciendo el borrador del mapa
entry-stage-checking = Revisando el mapa
entry-stage-unreadable-why = El lector de código falló en un archivo; buscando cuál. Después se deja fuera, y la próxima vez directamente.
entry-background-service-disconnected-map = El servicio en segundo plano se desconectó y no se hizo el mapa. Vuelve a intentarlo cuando se reconecte.
entry-map-wasn-t-made = No se hizo el mapa.
entry-map-wasn-t-made-2 = No se hizo el mapa; el motivo está en los mensajes.
entry-map-was-made-but = Se hizo el mapa, pero no se pudo abrir. Puedes abrirlo desde Abrir el mapa.
entry-keep-in-background = Continuar en segundo plano
entry-can-keep-working = Puedes cerrar este cuadro y seguir trabajando. Cuando el mapa esté listo, verás un aviso en la parte superior de la ventana para abrirlo. El proyecto actual seguirá a la vista.
entry-drafting-pill = Preparando el borrador
entry-show-progress = Ver progreso
entry-draft-ready-pill = Mapa listo
entry-draft-empty-what = { $name } · No se encontraron funciones para el mapa. Todavía no tiene pasos.
entry-draft-failed-pill = No se pudo crear el mapa
entry-draft-ready-announce = El mapa de { $name } está listo. Puedes abrirlo desde la parte superior de la ventana.
entry-drafting-what = { $name } · { $stage }
entry-draft-ready-what = { $name } · { $stages ->
    [one] { $stages } sección
   *[other] { $stages } secciones
}, { $steps ->
    [one] { $steps } paso
   *[other] { $steps } pasos
}
entry-from-map-you-can = ; de los archivos fuente propios del proyecto, el mapa alcanza { $covered } de { $files }
entry-draft-made-was-worked = Borrador hecho: { $stages ->
    [one] { $stages } sección
   *[other] { $stages } secciones
}, { $steps ->
    [one] { $steps } paso
   *[other] { $steps } pasos
}{ $share }. Se dedujo del código y nadie lo ha revisado aún.
entry-no-function-in-code = No se pudo dibujar en el mapa ninguna función del código.
entry-map-with-no-steps = { $why } Se hizo un mapa sin pasos; un agente puede dibujarlo.
entry-not-made-reason-in = No se hizo. El motivo está en los mensajes de la parte inferior de la ventana.
entry-didn-t-succeed = No funcionó
entry-text-2 = { $name }  { $word }
entry-draw-architecture-map-was = Se añadió «Dibujar el mapa de arquitectura» a pendientes.
entry-have-agent-draw-map = Que un agente dibuje el mapa
entry-map-has-no-steps = Este mapa aún no tiene pasos
entry-draft-from-code-or-agent = Puedes hacer un borrador desde el código sin modelo, normalmente en menos de un minuto (unos minutos en un proyecto grande), o pedir a un agente que lo dibuje.
entry-draft-from-code = Hacer un borrador desde el código
entry-agent-reads-code-architecture = Un agente lee el código a la manera del mapa de arquitectura y dibuja las secciones, los pasos y las interfaces. Al terminar vuelve como una actualización del mapa para que la revises; surte efecto cuando lo hagas.
entry-map-drawing-work-in = El trabajo de dibujar el mapa está en pendientes
entry-once-you-review-dispatch = Cuando lo revises y lo asignes, un agente empieza a dibujar. Al terminar vuelve como una actualización del mapa para que la revises, y las secciones y los pasos aparecen aquí.
entry-map-being-drawn = El mapa se está dibujando
entry-once-agent-finishes-you = Cuando un agente termine y lo hayas revisado, las secciones y los pasos aparecen aquí.
entry-see-progress = Ver el avance
entry-background-service-isn-t-2 = El servicio en segundo plano no está conectado, así que ahora no se puede asignar nada. Vuelve a intentarlo cuando se reconecte.
entry-nothing-fix-yet-have = Aún no hay nada que corregir. Primero, que un agente dibuje el mapa.
entry-map-drawing-work-already = El trabajo de dibujar el mapa ya está en marcha; ver el avance
entry-map-fixing-work-already = El trabajo de corregir el mapa ya está en marcha; ver el avance
entry-have-agent-fix-map = Que un agente corrija el mapa
entry-update-map-was-added = Se añadió «Actualizar el mapa» a pendientes; solo cambia estos pasos que no coinciden con el código.
entry-more =
    {""}
    …y { $shown } más
entry-see-which-ones = Ver cuáles
entry-match-code = { $count ->
    [one] { $count } lugar del mapa no coincide
   *[other] { $count } lugares del mapa no coinciden
} con el código
entry-usually-function-was-renamed = Normalmente una función se renombró, se movió a otro archivo o se borró. Que un agente cambie solo estos pasos; al terminar vuelve como una actualización del mapa para que la revises.

## Sample project
sample-sample-project-click-try = Este es un proyecto de ejemplo; haz clic y prueba lo que quieras. La próxima vez se abre como estaba.
sample-sample-project-couldn-t = No se pudo abrir el proyecto de ejemplo: { $message }

## Activity
activity-can-t-read-task = No se puede leer el mapa de la tarea: { $message }
activity-window-has-closed-open = Esta ventana se cerró; vuelve a abrirla.
activity-changed-functions-not-on = Funciones cambiadas fuera del mapa
activity-no-changed-functions-are = Ahora no hay funciones cambiadas fuera del mapa.
activity-put-each-function-into = Pon cada función en un paso o di que no pertenece a ninguno. El resultado se escribe en el mapa de la tarea y se fusiona con la entrega.
activity-no-open-questions-map = No hay preguntas abiertas, propuestas de mapa ni funciones que colocar.
activity-task-s-own-map = El mapa propio de esta tarea
activity-current-project-s-map = El mapa del proyecto actual
activity-checking-current-content = Comprobando el contenido actual…
activity-read-only = Solo lectura
activity-waiting-for-your-answer = Esperando tu respuesta
activity-asked = { $agent } preguntó · { $join }
activity-write-your-own-answer = Escribe tu propia respuesta
activity-waiting-for-approval = Pendiente de aprobación
activity-reading-map-proposal = Leyendo el mapa de la propuesta…
activity-for-now-can-only = Por ahora solo se puede ver, no aprobar.
activity-approved = Aprobada
activity-rejected = Rechazada
activity-state = Estado { $kind }
activity-s-in-do-list = Está en pendientes.
activity-add-do-list-again = Volver a añadir a pendientes
activity-choose-where-belongs = Elige dónde pertenece…
activity-belongs-no-step = No pertenece a ningún paso
activity-where-belongs = Dónde pertenece { $code }
activity-confirm = Confirmar
activity-confirm-where-belongs = Confirmar dónde pertenece { $code }
activity-confirm-belongs-no-step = ¿Confirmar que no pertenece a ningún paso?
activity-once-confirmed-map-stops = Una vez confirmado, el mapa deja de pedir que coloques esta función.
activity-worth-look = Vale la pena mirarlo

## Roles and agents
team-new-dispatches-use-these = Las nuevas asignaciones usan primero estos ajustes. Aún puedes cambiarlos en la revisión de la asignación; las tareas ya congeladas no se ven afectadas.
team-restore-default = Restaurar predeterminado
team-go-back-map-s = Volver a los ajustes del mapa
team-restore-default-2 = { $name }: restaurar predeterminado
team-couldn-t-read-activity = No se pudo leer la actividad: { $message }
team-refresh = Actualizar
team-workspace-has-no-agent = Este espacio de trabajo aún no tiene actividad de agentes.
team-task = Tarea «{ $of }»
team-steps = Pasos{"  "}
team-actual-model-can-t = Modelo real  no se puede comprobar
team-model-agent-reports = Modelo que dice el agente  { $reportedModel }
team-model-configured = Modelo configurado  { $configuredModel }
team-unverified = Sin verificar

## Activity
activity-unknown-source = Origen desconocido

## Map updates
mapupdate-copied-order-for-agent = Se copió la orden para el agente. Cuando el agente entregue sus cambios, aparecerán uno a uno encima del mapa y tú decides cuáles conservar.
mapupdate-map-update-agent-handed = La actualización del mapa que entregó el agente no pasó la comprobación
mapupdate-drop = Descartarla
mapupdate-delete-map-update-map = Borrar esta actualización del mapa; el mapa se queda como está
mapupdate-agent-handed-in-map = El agente entregó una actualización del mapa: { $count ->
    [one] { $count } cambio
   *[other] { $count } cambios
}
mapupdate-look-before-deciding-which = Mira antes de decidir cuáles conservar; lo que no aceptes no tocará el mapa. Después de aceptar, el mapa aún tiene que pasar la comprobación.
mapupdate-be-accepted = { $count ->
    [one] { $count } no se puede aceptar
   *[other] { $count } no se pueden aceptar
}: { $refused }
mapupdate-go-through-them = Revisarlos uno a uno
mapupdate-accept-all = Aceptar todo
mapupdate-accept-every-change = Aceptar todos los cambios
mapupdate-drop-all = Descartar todo
mapupdate-keep-none-them-map = No conservar ninguno; el mapa se queda como está
mapupdate-map-update = Actualización del mapa
mapupdate-all-map-updates-are = Todas las actualizaciones del mapa están resueltas.
mapupdate-agent-withdrew-map-update = El agente retiró esta actualización del mapa.
mapupdate-none = (ninguno)
mapupdate-before = Antes
mapupdate-after = Después
mapupdate-accept = Aceptar
mapupdate-accept-2 = Aceptar: { $title }
mapupdate-drop-2 = Descartar
mapupdate-drop-3 = Descartar: { $title }

## Drilling in
drillin-lines = líneas { $int }–{ $int2 }
drillin-line = línea { $int }
drillin-reply-being-written-ask = Se está escribiendo una respuesta. Pregunta sobre esta función cuando termine o la detengas.
drillin-about-function = Sobre la función { $str } ({ $str2 } { $lines }):{" "}
drillin-copied-change-order-for = Se copió la orden de cambio de { $str }; pégala a tu agente.
drillin-function-isn-t-in = Esta función no está en ningún paso del mapa, así que no puede ir a pendientes; copia la orden de cambio y pásasela directamente a un agente.
drillin-function = Función { $str } ({ $str2 } { $lines }): { $note }
drillin-added-do-list = Añadido a pendientes.
drillin-path-too-long-click = Esta ruta es demasiado larga. Haz clic en la barra de ruta para volver a un nivel anterior y luego baja de nuevo.
drillin-file-can-t-be = Este archivo ya no se encuentra; puede que se haya movido.

## Drafts
draft-aside-tests = Pruebas
draft-aside-examples = Ejemplos
draft-aside-others = Código de terceros
draft-aside-docs = Documentación
draft-aside-generated = Código generado
draft-aside-build = Scripts de compilación
draft-left-root = (carpeta raíz del repositorio)
draft-unreadable-root = carpeta raíz del repositorio
draft-whole-map-marked-as = Todo el mapa está marcado como revisado y ya no se marca como borrador.
draft-stages-marked-as-reviewed = Secciones { $join } marcadas como revisadas.
draft-map-s-steps-reach = De los archivos fuente propios del proyecto, los pasos del mapa alcanzan { $covered } de { $files } ({ $files2 } %). Se excluyen las pruebas, los ejemplos y las bibliotecas de terceros.{" "}
draft-not-reviewed-yet = { $count ->
    [one] { $count } sección aún sin revisar.
   *[other] { $count } secciones aún sin revisar.
}{" "}
draft-draft-worked-out-from = Borrador: deducido del código, aún sin revisar
draft-open-step-see-its = { $left }{ $reach }Abre un paso para ver sus funciones y su código fuente.
draft-where-doesn-t-reach = Adónde no llega
draft-see-which-code-map = Ver a qué código no llega el mapa y qué se dejó fuera del mapa como pruebas y ejemplos
draft-have-agent-improve = Que un agente lo mejore
draft-copy-order-for-your = Copiar una orden para tu agente: poner nombres, escribir descripciones, ajustar las secciones; cada cambio vuelve a ti para revisarlo
draft-all-reviewed = Todo revisado
draft-mark-whole-map-as = Marcar todo el mapa como revisado; ya no se marca como borrador
draft-about-draft = Sobre el borrador
draft-map-s-steps-reach-2 = Los pasos del mapa llegan a todos los archivos fuente.
draft-files-calls-don-t = Archivos a los que no llegan las llamadas
draft-text = { $dir } · { $files ->
    [one] { $files } archivo
   *[other] { $files } archivos
}
draft-not-listed = { $count ->
    [one] { $count } carpeta más sin listar
   *[other] { $count } carpetas más sin listar
}.
draft-not-drawn-into-map = No dibujado en el mapa
draft-text-2 = { $why }: { $files ->
    [one] { $files } archivo
    [many] { $files } archivos
   *[other] { $files } archivos
}
draft-draw-them-in-add = Para dibujarlos, añade pasos al mapa o haz que un agente mejore el mapa.
draft-place = { $name } en { $top }
draft-inventory = El cálculo parte de la lista de archivos fuente. De los { $indexed } archivos con funciones, los pasos muestran { $anchored } y permiten llegar a { $via } más mediante llamadas directas.
draft-without-functions = Archivos sin funciones indexadas ({ $count })
draft-unreached-functions = Archivos con funciones fuera de las rutas de llamadas ({ $count })
draft-reach-counts = El porcentaje indica a cuántos de los archivos fuente propios del proyecto que definen funciones se llega desde los pasos del mapa. Se excluyen las pruebas, los ejemplos, las bibliotecas de terceros, la documentación, el código generado, los scripts de compilación y los archivos ilegibles.
draft-unreadable-in = { $top } · { $count ->
    [one] { $count } archivo
   *[other] { $count } archivos
}
draft-unreadable = { $count ->
    [one] Se omitió { $count } archivo ilegible y se excluyó del cálculo
   *[other] Se omitieron { $count } archivos ilegibles y se excluyeron del cálculo
} ({ $where }).{" "}
draft-unreadable-title = Archivos que no se pudieron leer
draft-unreadable-why = El lector de código se detiene en estos archivos, así que el mapa los deja fuera por ahora. Los archivos no se modificaron.

## Background service
hostui-draft-still-running = Se sigue preparando el borrador del mapa de { $name }
hostui-closing-stops-draft = Al cerrar se detiene la creación. El mapa sin terminar no se guardará.
hostui-copied = Copiado
hostui-checked = Comprobado { $fromUnixTimeMilliseconds }
hostui-not-checked-yet = Aún sin comprobar
hostui-click-check-again = Haz clic para volver a comprobar
hostui-check-again = { $text }, volver a comprobar
hostui-can-t-watch-agent = No se puede vigilar la actividad de los agentes; aun así se actualiza cuando vuelves a la ventana: { $message }
hostui-added-do-list-in = Añadido a pendientes ({ $host ->
    [one] { $host } elemento
   *[other] { $host } elementos
} en total).
hostui-reply-being-written-ask = Se está escribiendo una respuesta. Pregunta sobre la selección o plantea un requisito cuando termine o la detengas.
hostui-nothing-waiting-for-you = Nada te espera
hostui-when-something-needs-your = Cuando algo necesite tu decisión, aparecerá aquí.
hostui-still-running = { $count ->
    [one] Aún se está ejecutando { $count } tarea
   *[other] Aún se están ejecutando { $count } tareas
}
hostui-reply-still-being-written = Aún se está escribiendo una respuesta
hostui-close-anyway = { $what }; ¿cerrar de todos modos?
hostui-closing-stops-agents-first = Al cerrar se detienen primero los agentes. Los archivos de las tareas y los cambios hechos se conservan; más adelante puedes empezar una nueva ronda para seguir.
hostui-stop-close = Detener y cerrar

## Flow
flow-requirement = { $id } { $title }, requisito: { $reqText }
flow-text = { $count ->
    [one] { $count } pregunta
   *[other] { $count } preguntas
}
flow-tests-expired-code-changed = Pruebas caducadas: el código cambió, así que los resultados anteriores no cuentan como aprobados
flow-tests-failed-some-bound = Pruebas fallidas: algunas pruebas vinculadas fallaron o dieron error
flow-tests-passed-all-bound = Pruebas aprobadas: todas las pruebas vinculadas pasan con el código actual
flow-parallel = En paralelo
flow-hands-out = Entrega { $handoff }
flow-off-main-path = {" "}(fuera de la ruta principal)

## Selection
selection-ask-about-selection-read = Preguntar sobre la selección; solo lectura, no se crea ninguna tarea
selection-raise-requirement = Plantear un requisito
selection-raise-requirement-about-selection = Plantear un requisito sobre la selección; el agente vuelve con un plan que puedes asignar
selection-add-do-list-ctrl = Añadir a pendientes (Ctrl+Intro)
selection-copy-change-order-ctrl = Copiar orden de cambio (Ctrl+C)
selection-clear-selection = Quitar la selección
selection-actions-on-selection = Acciones sobre la selección
selection-trace = Seguir { $text }

## Activity strip
strip-task-activity = Actividad de las tareas
strip-background-service-disconnected = El servicio en segundo plano se desconectó
strip-reconnect = Reconectar
strip-reconnect-then-check-tasks = Reconectar y luego comprobar el estado de las tareas
strip-stop-keep = Detener y conservar
strip-stop-round-changes-so = Detener esta ronda; se conservan los cambios hechos
strip-running = { $count ->
    [one] { $count } tarea en ejecución
   *[other] { $count } tareas en ejecución
}
strip-waiting-for-you = { $count ->
    [one] { $count } tarea te espera
   *[other] { $count } tareas te esperan
}
strip-switch-task = { $text }, cambiar de tarea

## Engine
engine-installation-incomplete-archmap-exe = La instalación está incompleta: falta coevon.exe. Vuelve a instalar.
engine-reading-map-failed-engine = Falló la lectura del mapa: el motor no devolvió nada.
engine-map-data-can-t = No se pueden leer los datos del mapa: { $message }
engine-map-switched = Se cambió el mapa; vuelve a abrirlo.
engine-unknown-map-edit = Edición de mapa desconocida
engine-open-map-workspace-question = Abre primero el mapa del espacio de trabajo de la pregunta.
engine-open-map-workspace-proposal = Abre primero el mapa del espacio de trabajo de la propuesta.
engine-map-file-not-found = No se encuentra el archivo del mapa: { $mapPath }
engine-map-engine-can-t = No se puede iniciar el motor del mapa.
engine-map-operation-failed-exit = Falló la operación del mapa (código de salida { $exitCode })

## Background service link
host-installation-incomplete-archmap-host = La instalación está incompleta: falta coevon-host.exe. Vuelve a instalar.
host-background-service-can-t = No se puede iniciar el servicio en segundo plano. Cierra la ventana y vuelve a abrirla; si no basta, vuelve a instalar.
host-background-service-isn-t = El servicio en segundo plano no responde. Cierra la ventana y vuelve a abrirla.
host-window-background-service-are = La ventana y el servicio en segundo plano son de versiones distintas. Vuelve a instalar.
host-background-service-quit-as = El servicio en segundo plano se cerró nada más iniciarse. Cierra la ventana y vuelve a abrirla; si no basta, vuelve a instalar.
host-background-service-disconnected-s = El servicio en segundo plano se desconectó; no se sabe si este paso se completó. Reconecta y comprueba el estado de la tarea.
host-background-service-quit = El servicio en segundo plano se cerró: { $detail }
host-background-service-quit-2 = El servicio en segundo plano se cerró.
host-background-service-isn-t-2 = El servicio en segundo plano no está conectado; reconecta.
host-background-service-disconnected-so = El servicio en segundo plano se desconectó, así que este paso no se envió. Reconecta y vuelve a intentarlo.

## Changes view
diff-previous-page-changes = Página anterior de cambios
diff-next-page-changes = Página siguiente de cambios
diff-only-first-48-kib = Solo se muestran los primeros 48 KiB de cambios. Mira todo en VS Code.
diff-from-line = Desde la línea { $value }
diff-new-file = {" "}(archivo nuevo)
diff-deleted = {" "}(borrado)
diff-was = {" "}(antes { $line })
diff-binary-file-content-not = Archivo binario, no se muestra el contenido

## Rich text
markdown-long-so-only-first = Es largo, así que solo se muestran las primeras { $maxLines } líneas. Copia el original para verlo todo.
markdown-image-not-loaded = [Imagen: { $alt }, sin cargar]
markdown-text = { $text } ({ $target })
markdown-open-link-in-browser = ¿Abrir este enlace en el navegador?
markdown-copy-code = Copiar código
markdown-code-copied = Código copiado

## Waiting for you
decisions-task = Tarea
decisions-agent-question = Pregunta del agente
decisions-map-proposal = Propuesta de mapa
decisions-plan = Plan
decisions-limit-reached = Límite alcanzado
decisions-deal-with = Por resolver
decisions-involves = Afecta a{" "}
decisions-more = {" "}y { $count } más

## Tags
tags-pinned = Fijado
tags-open = Abierto
tags-closed = Cerrado
tags-alt = { $open } (Alt+{ $index })
tags-close = Cerrar
tags-open-2 = Abrir
tags-unpin = Desfijar { $name }
tags-pin-so-stays-open = Fijar { $name } para que siga abierto cuando se abran otras pestañas

## Notifications
notify-waiting-for-you-new = Esperándote: { $count } nuevos, { $count2 } en total
notify-waiting-for-you = Esperándote: { $count ->
    [one] { $count } elemento
   *[other] { $count } elementos
}
notify-waiting-for-you-nothing = Esperándote: nada
notify-something-new-waiting-for = Algo nuevo espera tu decisión ({ $count } en total)
notify-new-things-are-waiting = { $count } cosas nuevas esperan tu decisión ({ $count2 } en total)
notify-open-archmap-see = Abre Coevon para verlo

## Tips
tips-click-step-try = Haz clic en un paso para probar
tips-right-pane-says-what = El panel derecho dice qué hace, dónde está su código y hasta dónde llegaría un cambio.
tips-once-selected = Una vez seleccionado
tips-you-can-ask-what = Puedes preguntar qué hace o plantear un requisito de negocio para él.

## App
app-something-went-wrong-in = Algo falló en la ventana; las tareas no se ven afectadas. El motivo está en el registro y puedes seguir; si se repite, reinicia Coevon

## Pane splitter
splitter-resize-right-pane = Cambiar el tamaño del panel derecho

## Rich text
markdown-no-description = sin descripción

## Words named in XAML
pane-chat = Chat y planes
pane-close = Cerrar el panel derecho
pane-close-tip = Cerrar el panel derecho (Ctrl+I)
zoom-out = Alejar
zoom-out-tip = Alejar (-)
zoom-fit-tip = Ajustar a la ventana (0)
zoom-in = Acercar
zoom-in-tip = Acercar (+)
flow-answer-tip = Abrir para responder
flow-changed-tip = Este paso tiene cambios sin commit en el espacio de trabajo
modules-tab = Módulos
modules-kind-environment-variable = Variables de entorno
modules-kind-external-http = HTTP externo
modules-kind-external-address = Direcciones externas
modules-kind-external-service = Servicios externos
modules-kind-http-client = Clientes HTTP
modules-kind-public-interface = Interfaces externas
modules-kind-http-service = Servicios HTTP
modules-kind-database = Bases de datos
modules-kind-database-table = Tablas de base de datos
modules-kind-data = Datos
modules-kind-peripheral = Periféricos
modules-kind-host-extension = Puntos de extensión del host
modules-kind-mcp = Servidores MCP
modules-kind-cli = Puntos de entrada de la CLI
modules-kind-script = Scripts
modules-kind-workflow = Flujo de desarrollo
modules-kind-plugin-entry = Puntos de entrada de complementos
modules-kind-device-tree = Nodos del árbol de dispositivos
modules-kind-service = Servicios
modules-kind-process = Procesos
modules-kind-background = Contextos en segundo plano
modules-kind-extension-context = Contextos de extensión
modules-kind-content-script = Scripts de contenido
modules-kind-extension-page = Páginas de extensiones
modules-kind-browser-api = API del navegador
modules-kind-host-api = API del host
modules-kind-site-access = Acceso a sitios
modules-kind-command = Comandos
modules-kind-extension-host = Hosts de extensiones
modules-kind-view = Vistas
modules-kind-custom-editor = Editores personalizados
modules-kind-settings = Ajustes
modules-kind-config = Configuración
modules-kind-language = Idiomas
modules-kind-shortcut = Atajos de teclado
modules-kind-plugin-class = Clases principales de complementos
modules-kind-main-thread = Hilo principal
modules-kind-ui = Interfaz de usuario
modules-kind-agent-extension = Extensiones de agentes
modules-kind-slash-command = Comandos de barra
modules-kind-subagent = Subagentes
modules-kind-hook = Ganchos
modules-kind-clock = Relojes
modules-kind-system = Sistema
modules-kind-interrupt-controller = Controladores de interrupciones
modules-kind-serial = Puertos serie
modules-kind-flash = Memoria flash externa
modules-kind-storage = Almacenamiento
modules-kind-timer = Temporizadores
modules-kind-ethernet = Ethernet
modules-kind-memory-card = Tarjetas de memoria
modules-kind-external-memory = Memoria externa
modules-kind-audio = Audio
modules-kind-display = Pantalla
modules-kind-camera = Cámaras
modules-kind-watchdog = Temporizadores de vigilancia
modules-kind-rtc = Relojes de tiempo real
modules-kind-compute = Unidades de cálculo
modules-kind-middleware = Middleware
modules-kind-debug-timebase = Depuración y base de tiempo
modules-pins-tab = Tabla de pines
modules-attach-evidence = Adjuntar evidencia
modules-attach-evidence-tip = Adjuntar un registro, una traza de llamadas, una captura serie o CAN al módulo seleccionado
modules-add-module-tip = Escribir a mano un módulo de interfaz en el mapa
modules-evidence-tip = Selecciona un módulo para ver sus evidencias abajo y en el panel de propiedades
modules-pin = Pin
modules-signal = Señal
modules-mode = Modo
modules-module = Módulo
modules-none-yet = Aún no hay módulos de interfaz
modules-none-said = Aquí aparecen los periféricos, servicios externos y bases de datos que toca el programa. Puedes añadir uno a mano primero.

## How a step relates to a module (the map's own words)
how-receive = recibe
how-read = lee
how-write = escribe
how-configure = configura
how-use = usa
how-interrupt = interrupción

## Next steps
guide-stopping-waiting-for-wrap = Deteniendo; esperando a que termine
guide-wait-for-finish-you = Espera a que termine; puedes detenerlo si hace falta
guide-wait-for-step-finish = Espera a que termine este paso
guide-activity-log-follows-every = El registro de actividad sigue cada acción. La tarea no se puede cambiar mientras se ejecuta.
guide-first-check-run-didn = Comprueba primero la ejecución que no terminó bien
guide-program-running-has-quit = El programa que la ejecutaba se cerró, así que el worktree puede tener trabajo a medias. Después de comprobarlo, decide si empezar una nueva ronda.
guide-you-can-start = Puedes iniciar { $after }
guide-once-started-agent-can = La IA trabaja en una copia. Los cambios no autorizados impiden la integración. Puedes detenerla y conservar los cambios.
guide-next-start = Siguiente: iniciar { $after }
guide-choose-phase-then-start = Elige esta fase y luego inicia la implementación.
guide-review = Revisar { $after }
guide-look-at-red-lines = Mira primero las líneas rojas, la nota de entrega y los cambios, y luego revisa.
guide-next-review = Siguiente: revisar { $after }
guide-choose-phase-then-review = Elige esta fase y luego revisa.
guide-write-reason-start-new = Escribir el motivo y empezar una nueva ronda
guide-after-stopping-round-can = Tras detenerla, la ronda no puede seguir donde estaba; se conservan los cambios del worktree.
guide-see-why-was-sent = Ver por qué se devolvió y empezar una nueva ronda
guide-review-evidence-says-what = Las evidencias de la revisión dicen qué no pasó. Di qué cambiar y luego empieza una nueva ronda.
guide-review-what-will-be = Revisar lo que se va a fusionar
guide-every-phase-passed-review = Todas las fases superaron la revisión. Antes de fusionar se vuelve a verificar el recibo; no se hace ningún commit hasta que confirmes.
guide-nothing-committed-target-branch = No se hace ningún commit ni se modifica la rama de destino hasta que confirmes.
guide-deal-with-reason-then = Resolver el motivo y revisar otra vez
guide-not-merged-into-target = Aún no se fusionó en la rama de destino. Cuando resuelvas los motivos de abajo, podrás revisar y confirmar el mismo contenido otra vez.
guide-see-what-was-found = Ver qué se encontró mal después de la fusión
guide-code-already-on-target = El código ya está en la rama de destino. Mira el motivo y resuélvelo pronto.
guide-nothing-for-you-do = No tienes nada que hacer
guide-revert-has-been-checked = Se comprobó la reversión; puedes revisarla en el registro de actividad.
guide-records-evidence-are-kept = Los registros y las evidencias se conservan; puedes revisarlos cuando quieras.

## Activity log
tl-service = Servicio
tl-action-background-service-recorded = Una acción que registró el servicio en segundo plano
tl-actual-changes-background-service = Los cambios reales que el servicio en segundo plano comprobó con Git
tl-compiler = Compilador
tl-what-compiler-reported = Lo que informó el compilador
tl-action-you-confirmed = Una acción que confirmaste
tl-agent-says = Según el agente
tl-what-agent-said-about = Lo que el agente dijo de sí mismo; el servicio en segundo plano no lo comprobó
tl-unnamed-action = Acción sin nombre
tl-running-command = Ejecutando un comando
tl-ran-command = Ejecutó un comando
tl-changing-files = Cambiando archivos
tl-calling-tool = Llamando a una herramienta
tl-called-tool = Llamó a una herramienta
tl-used-tool = Usó una herramienta
tl-searching-web = Buscando en la web
tl-searched-web = Buscó en la web
tl-model-working = El modelo está trabajando
tl-tool-request-blocked = Petición de herramienta bloqueada
tl-refused = Rechazado
tl-succeeded = Correcto
tl-failed-exit-code = Fallido · código de salida { $code }
tl-run-s-usage = Uso de esta ejecución
tl-limit-reached-round-stopped = Límite alcanzado; esta ronda se detuvo
tl-round-s-phase-limits = Se actualizaron los límites de fase de esta ronda
tl-dispatch-confirmed-scope-prompts = Asignación confirmada; alcance y prompts congelados
tl-required-test-command-saved = Comando de prueba obligatoria guardado
tl-implementation-started = Implementación iniciada
tl-checked-changed = Comprobado: { $files_count ->
    [one] { $files_count } archivo cambiado
   *[other] { $files_count } archivos cambiados
}
tl-phase-delivered = Fase entregada
tl-review-done = Revisión terminada
tl-review-interrupted = Revisión interrumpida
tl-required-test-started = Prueba obligatoria iniciada
tl-required-test-finished = Prueba obligatoria terminada
tl-didn-t-pass-exit = Fallido · código de salida { $code }
tl-no-result = Sin resultado
tl-required-test-expired = Prueba obligatoria desactualizada
tl-required-test-interrupted = Prueba obligatoria interrumpida
tl-review-results-confirmed = Resultados de la revisión confirmados
tl-ready-merge = Listo para fusionar
tl-item = Punto { $as_str }: { $as_str2 }
tl-per-item-sign-off = Motivos de aprobación punto por punto registrados
tl-task-stopped-worktree-kept = Tarea detenida; worktree conservado
tl-last-run-didn-t = La última ejecución no terminó bien
tl-phase-handed-over = Fase relevada a { $to }
tl-external-tracker-references-updated = Referencias del gestor externo actualizadas
tl-actual-model = Modelo real
tl-claimed-steps = Pasos reclamados
tl-reported-progress = Avance informado
tl-asked-question = Hizo una pregunta
tl-proposed-map-change = Propuso un cambio en el mapa
tl-sent-report = Envió un informe
tl-checkpoint-recorded = Punto de control registrado
tl-merge-confirmed = Fusión confirmada
tl-reverting-merge-confirmed = Reversión de la fusión confirmada
tl-merge-reverted = Fusión revertida
tl-revert-refused = Reversión rechazada
tl-revert-record-not-verified = Registro de reversión sin verificar
tl-merged-into-target-branch = Fusionado en la rama de destino
tl-merged-check-afterwards-found = Fusionado; la comprobación posterior encontró un problema
tl-needs-attention = Requiere atención
tl-external-map-updated = Mapa externo actualizado
tl-applied = Aplicado
tl-task-committed-not-merged = Commit de la tarea creado; aún no se fusionó en la rama de destino
tl-waiting-merge = Esperando a fusionar
tl-merge-refused = Fusión rechazada
tl-s = { $ms },{ $ms2 } s
tl-min-s = { $minutes } min { $ms } s

## Service calls
calls-do-item-has-changed = Este pendiente cambió; compruébalo antes de seguir.
calls-map-was-switched-refresh = Se cambió el mapa; actualiza la actividad.
calls-map-s-activity-list = La lista de actividad del mapa está incompleta; vuelve a leerla.
calls-map-being-made-for = Espera a que el borrador actual termine o se detenga antes de empezar otro.
calls-repository-isn-t-in = Ese repositorio no está en el grupo de repositorios o no está en este equipo
calls-added-from = se añadió { $step } de { $repo }
calls-changed-how-used = se cambió cómo se usa { $step }
calls-repository-isn-t-in-2 = Ese repositorio no está en el grupo de repositorios o no está en este equipo.
calls-path-too-long-go = Esta ruta es demasiado larga; vuelve al mapa y entra de nuevo.
calls-record-has-no-source = Este registro no tiene ninguna ubicación de código que abrir.
calls-only-items-business-plan = Solo a los elementos de un plan de negocio se les pueden añadir archivos.
calls-dispatch-review-sheet-has = Se cerró la hoja de revisión de la asignación.
calls-role-can-t-be = No se encuentra ese rol.
calls-role-s-settings-can = No se encuentran los ajustes de ese rol.
calls-phase-depends-on-isn = La fase de la que depende no es válida.
calls-enter-test-name = Escribe el nombre de la prueba.
calls-review-sheet-changed-before = La hoja de revisión cambió antes de que confirmaras; vuelve a comprobarla.
calls-project-s-roles-are = Se guardaron los roles del proyecto.
calls-choose-codex-claude-or = Elige Codex, Claude o Gemini.
calls-step-no-longer-on = Ese paso ya no está en el mapa.
calls-choose-task-first = Elige primero una tarea.
calls-task-or-round-has = La tarea o la ronda cambió; compruébalo antes de seguir.
calls-enter-review-reason = Escribe el motivo de la revisión.
calls-what-will-be-merged = Lo que se va a fusionar cambió; vuelve a revisarlo.
calls-enter-message = Escribe el mensaje.
calls-confirm-external-map-s = Confirma primero la actualización del mapa externo.

## Chat (service)
hchat-looking-up-client-s = Consultando la lista de modelos del cliente…
hchat-model-list-connection-closed = Se cerró la conexión con la lista de modelos
hchat-model-list = Lista de modelos de { $provider }: { $e }
hchat-model-connection-closed = Se cerró la conexión con el modelo
hchat-plan-can-t-go =
    {""}
    {""}
    El plan no puede pasar a la asignación: { $e }
hchat-file-must-be-inside = Un @archivo debe estar dentro del proyecto.
hchat-file-can-t-be = No se encuentra el archivo o no se puede leer.
hchat-project-folder-can-t = No se puede leer la carpeta del proyecto.
hchat-file-isn-t-in = El archivo no está en el proyecto.
hchat-no-permission-read = Sin permiso para leerlo.
hchat-attachment-s-size-can = No se puede leer el tamaño del adjunto.
hchat-attachment-bytes-over-64 = El adjunto ocupa { $size } bytes, más que el límite de 64 KiB.
hchat-attachment-must-be-utf = Un adjunto debe ser texto UTF-8 de 64 KiB como máximo.
hchat-conversation-already-running = Ya hay una conversación en curso.
hchat-open-map = Abrir un mapa
hchat-enter-question-actual-model = Escribe la pregunta y el ID real del modelo.
hchat-unknown-agent = Agente desconocido
hchat-version-plan-doesn-t = Esa versión del plan no existe.
hchat-there-s-newer-version = Hay una versión más reciente del plan; da tu opinión sobre esa.
hchat-there-s-newer-version-2 = Hay una versión más reciente del plan; usa esa.
hchat-version-has-no-business = Esta versión no tiene plan de negocio.
hchat-plan-has-no-such = El plan no tiene ese elemento.
hchat-plan-s-record-has = El registro del plan ha cambiado; quita el pendiente antiguo y vuelve a añadirlo.
hchat-linked-existing-do-item = Vinculado al pendiente existente · { $title }
hchat-already-in-do-list = «{ $title }» ya está en la lista de pendientes.
hchat-added-do-list = Añadido a la lista de pendientes · { $step }
hchat-for-business-plan-add = Para un plan de negocio, añade cada elemento a la lista de pendientes desde Desglose técnico.
hchat-round-was-question-there = Esta ronda fue una pregunta; no hay plan que pasar a la lista de pendientes.
hchat-plan-isn-t-tied = Este plan no está vinculado a ningún paso. Añade pasos al contexto y vuelve a hacerlo.
hchat-plan-in-do-list = El plan está en la lista de pendientes.
hchat-plan-in-do-list-2 = El plan está en la lista de pendientes; se conservaron las órdenes de cambio que escribiste: { $join }
hchat-chosen-can-t-be = { $status }. El modelo elegido, { $model }, no se puede usar ahora; elige otro
hchat-claude-s-official-list = La lista oficial de Claude tiene { $usable_count ->
    [one] { $usable_count } modelo
   *[other] { $usable_count } modelos
} para elegir
hchat-these-can-t-confirm = . Estos no pueden confirmar qué modelo respondió de verdad, así que aún no se ofrecen: { $join }
hchat-returned = { $provider } devolvió { $live_count ->
    [one] { $live_count } modelo
   *[other] { $live_count } modelos
}
hchat-read = Leído · { $display } · { $bytes }
hchat-read-2 = Leído · { $display }

## Service views
view-workspace-clean = Espacio de trabajo limpio
view-text = { $dirty ->
    [one] { $dirty } cambio sin commit
   *[other] { $dirty } cambios sin commit
}
view-nothing-committed-yet = Aún no se ha creado ningún commit
view-not-on-branch = No está en una rama { $hint }
view-not-in-git = No está en Git
view-can-t-check-workspace = No se puede comprobar el espacio de trabajo
view-checking-workspace = Comprobando el espacio de trabajo…
view-text-2 = { $text } ({ $detail })
view-text-3 = { $a }, { $b }
view-more = { $a }, { $b } y { $titles_count } más
view-task = esta tarea
view-text-4 = «{ $title }»
view-can-be-checked-once = Se puede comprobar cuando todas las fases hayan pasado la revisión
view-interrupted = Interrumpido
view-expired = Desactualizado
view-not-run-yet = Aún sin ejecutar
view-no-command-set-yet = Aún no hay comando
view-stopped-as-asked-didn = Detenido a petición, sin terminar
view-over-time-limit-stopped = Superó el tiempo límite, detenido
view-round-command-or-files = La ronda, el comando o los archivos cambiaron después de ejecutarlo; vuelve a ejecutarlo
view-merged-check-found-problem = Fusionado; la comprobación encontró un problema
view-external-map-applied-code = Mapa externo aplicado; la rama de código no cambió
view-merge-refused = Fusión rechazada
view-task-committed-not-merged = Commit de la tarea creado; aún no se fusionó en la rama de destino
view-workspace-integrity = Integridad del espacio de trabajo
view-role-scope = Rol / alcance
view-read-only-review = Revisión de solo lectura
view-code-locations = Ubicaciones del código
view-business-review = Revisión de negocio
view-not-verified = Sin verificar
view-not-applicable = No aplica
view-took = Tardó { $took }

## Activity work
aw-task-folder-missing = Falta la carpeta de la tarea
aw-task-doesn-t-belong = La tarea no pertenece al worktree de este proyecto.
aw-map-has-no-file = El mapa no tiene nombre de archivo
aw-task-map-isn-t = El mapa de la tarea no está en la carpeta propia de este proyecto.
aw-task-s-git-worktree = El worktree de Git o la rama de la tarea ha cambiado.
aw-changed-files = Archivos cambiados
aw-places-reached = Lugares alcanzados
aw-functions-not-confirmed = Funciones sin confirmar
aw-place-not-on-map = Un lugar que no está en el mapa
aw-code-location-needs-checking = Hay que comprobar la ubicación del código
aw-task-has-passed-review = La tarea ha pasado la revisión; esta página es de solo lectura.
aw-original-task-has-passed = La tarea original ha pasado la revisión o se ha fusionado; esta página es de solo lectura.
aw-map-or-task-changed = El mapa o la tarea cambió mientras se leía; vuelve a comprobarlo.
aw-map-changed-after-was = El mapa cambió después de mostrarse; vuelve a comprobarlo.
aw-question-doesn-t-match = La pregunta no corresponde a esta comprobación
aw-answer-was-written-into = La respuesta se escribió en el historial del mapa mostrado.
aw-proposal-doesn-t-match = La propuesta no corresponde a esta comprobación
aw-proposal-approved-its-differences = La propuesta está aprobada y sus diferencias registradas.
aw-proposal-rejected = La propuesta está rechazada.
aw-changed-functions-can-only = Las funciones cambiadas solo se pueden colocar dentro de un worktree de tarea
aw-function-no-longer-waiting = Esta función ya no espera a ser colocada; vuelve a comprobarlo.
aw-task-s-content-changed = El contenido de la tarea cambió; vuelve a comprobarlo.
aw-placed-in-task-map = { $code } colocado en el mapa de la tarea
aw-refresh-isn-t-write = Actualizar no es una escritura
aw-older-task-s-content = El contenido o el estado de la tarea anterior cambió; vuelve a comprobarlo.
aw-check-current-content-first = Comprueba primero el contenido actual
aw-checking-please-wait = Comprobando; espera un momento.
aw-window-has-closed = Esta ventana se ha cerrado.
aw-approved-proposal-can-t = No se encuentra esa propuesta aprobada; vuelve a comprobarlo.
aw-checking-thread-has-ended = El hilo de comprobación ha terminado
aw-checking-current-state-failed = { $note } Falló la comprobación del estado actual: { $e }
aw-map-change = Cambio del mapa

## Task actions
ha-implementing = Implementando
ha-independent-review-running = Revisión independiente en curso
ha-submitting-your-review = Enviando tu revisión
ha-checking-review-results = Comprobando los resultados de la revisión
ha-starting-new-round = Empezando una nueva ronda
ha-preparing-merge-review = Preparando la revisión de la fusión
ha-merging = Fusionando
ha-preparing-revert-review = Preparando la revisión de la reversión
ha-reverting-merge = Revirtiendo la fusión
ha-reading-test-results = Leyendo los resultados de las pruebas
ha-saving-test-command = Guardando el comando de prueba
ha-running-required-tests = Ejecutando las pruebas obligatorias
ha-handing-over-next-phase = Relevando a la siguiente fase
ha-exporting-summary = Exportando el resumen
ha-updating-external-tracker = Actualizando el gestor externo
ha-wait-for-current-action = Espera a que termine la acción en curso
ha-task-has-nothing-running = Esta tarea no tiene nada en ejecución.
ha-task-doing-another-step = Esta tarea está haciendo otro paso; vuelve a intentarlo cuando termine.
ha-reference-material-over-64 = El material de referencia supera 64 KiB
ha-external-reference-json-isn = El JSON de referencia externa no es válido: { $e }
ha-test = { $name }: prueba { $known }
ha-stopped-as-asked = { $name } se detuvo a petición · { $e }
ha-step-was-interrupted-unexpectedly = Este paso se interrumpió inesperadamente; vuelve a intentarlo.
ha-copied-s-summary-references = Se copiaron el resumen y las referencias de { $name }
ha-added = { $name }: { $count ->
    [one] { $count } referencia del gestor externo añadida
   *[other] { $count } referencias del gestor externo añadidas
}
ha-updated = { $name } actualizado
ha-reverted-s-merge = Se revirtió la fusión de { $name }
ha-committed-but-not-merged = { $name }: commit creado, pero aún no fusionado en la rama de destino · { $reason }
ha-s-external-map-updated = El mapa externo de { $name } está actualizado; { $if }. El original tiene copia en la carpeta de la tarea
ha-code-merged-into-target = el código está fusionado en la rama de destino
ha-target-branch-didn-t = la rama de destino no cambió
ha-merged-into-target-branch = { $name } está fusionado en la rama de destino
ha-merged-into-target-branch-2 = { $name } está fusionado en la rama de destino · { $reason }

## Task view
tv-task-s-worktree-moved = El worktree de la tarea se movió; actualiza las tareas antes de abrirlo.
tv-worktree-can-t-be = Este worktree no se puede abrir en VS Code.
tv-worktree-path-can-t = { $id }: no se puede verificar la ruta del worktree
tv-git-baseline-isn-t = { $id }: la base de Git no es válida
tv-external-map-applied = Mapa externo aplicado
tv-review-passed = Revisión aprobada
tv-delivered-waiting-for-review = Entregado, esperando revisión
tv-run-didn-t-finish = Una ejecución no terminó; hay que comprobarla
tv-assigned = Asignada
tv-committed-waiting-merge = Commit creado, esperando la fusión
tv-review-confirmed-waiting-merge = Revisión confirmada, esperando la fusión
tv-waiting-for-review-be = Esperando que se confirme la revisión
tv-waiting-run = Esperando para ejecutarse
tv-some-phases-delivered = Algunas fases entregadas
tv-red-line-checking-thread = El hilo de comprobación de líneas rojas ha terminado
tv-phase-has-no-delivery = Esta fase no tiene entrega
tv-past-delivery-has-no = Esta entrega anterior no tiene registro de los cambios de la fase
tv-changes-when-phase-delivered =
    Los cambios cuando esta fase entregó
    { $body }
tv-every-change-since-dispatch =
    Todos los cambios desde la asignación
    { $from_utf8_lossy }
tv-candidate-changes-external-map =
    {""}
    Cambios candidatos al mapa externo
    {""}
tv-worktree-changed-while-reading = El worktree cambió durante la lectura; vuelve a mirar los cambios.

## Task actions
ha-code-merged = el código está fusionado en la rama de destino
ha-target-unchanged = la rama de destino no cambió

## Chat (service)

## Assembly (service)
asm-new-project-s-map = No se puede leer el mapa del nuevo proyecto: { $e }
asm-new-project-s-map-2 = El mapa del nuevo proyecto no tiene el formato correcto: { $e }
asm-map-has-be-in = El mapa tiene que estar en una carpeta
asm-new-project-s-folder = No se puede crear la carpeta del nuevo proyecto: { $e }
asm-folder-already-has-map = Esta carpeta ya tiene un mapa. Para añadirle módulos, simplemente ábrela.
asm-new-project = Nuevo proyecto
asm-new-project-put-together = Un nuevo proyecto ensamblado a partir de módulos existentes. Cada paso dice de qué repositorio viene y cómo se usa; cuando su código entra, ya está incorporado.
asm-has-no-map-yet = { $source } aún no tiene mapa. Ábrelo y dibuja uno primero.
asm-s-map-has-no = El mapa de { $source } no tiene { $step }
asm-there-s-no-assembly = No hay ningún cambio de ensamblaje que deshacer o rehacer.
asm-map-couldn-t-be = No se pudo volver a escribir el mapa: { $e }
asm-step-other-steps-in = Este paso está en { $iter } y los demás pasos del nuevo proyecto están en { $iter2 }: lenguajes distintos. Elige «Solo de referencia» o conéctalos mediante una interfaz.
asm-new-project-s-map-3 = El mapa del nuevo proyecto no está en una carpeta docs.
asm-repository-has-no-map = Este repositorio aún no tiene mapa.
asm-code-reading-thread-ended = El hilo de lectura del código terminó inesperadamente
asm-assembly-order-thread-ended = El hilo del orden de ensamblaje terminó inesperadamente
asm-new-project-s-map-4 = El mapa del nuevo proyecto aún no tiene pasos añadidos desde otros repositorios.
asm-source-isn-t-in = La fuente { $name } no está en el grupo de repositorios; vuelve a añadirla primero.
asm-has-no-map = { $name } no tiene mapa

## Project maps
pmaps-interface-modules-couldn-t = No se pudieron leer los módulos de interfaz de los ajustes del proyecto; el agente los añadirá al dibujar el mapa
pmaps-choose-repository-folder = Elige una carpeta de repositorio
pmaps-repository-folder-has-no = La carpeta del repositorio no tiene nombre
pmaps-repository-already-has-map = Este repositorio ya tiene mapa; ábrelo directamente
pmaps-can-t-check-whether = No se puede comprobar si el repositorio ya tiene mapa
pmaps-can-t-find-archmap = No se encuentra la carpeta de datos de Coevon
pmaps-can-t-read-repository = No se puede leer el nombre de la carpeta del repositorio
pmaps-there-s-already-file = Ya hay un archivo ahí; elige otro lugar
pmaps-map-in-repository = Este mapa está en el repositorio. El borrador desde el código solo es para mapas guardados en la carpeta propia de la aplicación; no se escribe nada en el repositorio.
pmaps-map-has-steps-now = Este mapa ya tiene pasos, así que no se ha sobrescrito.
pmaps-choose-where-map-file = Elige dónde va el archivo del mapa
pmaps-can-t-find-map = No se encuentra la carpeta del mapa
pmaps-choose-place-in-archmap = Elige un lugar en la carpeta de datos de Coevon, fuera del repositorio
pmaps-can-t-find-project = No se encuentran las preferencias del proyecto
pmaps-place-keeps-project-preferences = Este lugar guarda las preferencias del proyecto; elige otro
pmaps-can-t-make-map = No se puede crear la carpeta del mapa
pmaps-can-t-make-map-2 = No se puede crear el borrador del mapa
pmaps-can-t-write-map = No se puede escribir el borrador del mapa
pmaps-can-t-save-map = No se puede guardar el borrador del mapa

## Repo group (service)
rgroup-repository-set-map-only = Este repositorio está configurado como solo mapa: su código no se lee, así que no se puede ver aquí. Desmarca «Solo mapa» en el grupo de repositorios.
rgroup-system-stale = El grupo o un mapa cambió durante la creación del mapa del sistema. Vuelve a generarlo.
rgroup-empty-member = Todos los repositorios del grupo deben tener un nombre.
rgroup-changed = El grupo de repositorios cambió en otro lugar. Vuelve a abrir la ventana e inténtalo de nuevo.
rgroup-already-here = Este repositorio ya está aquí o está ocupado.
rgroup-repo-group-couldn-t = No se pudo guardar el grupo de repositorios: { $e }
rgroup-repo-group-file-couldn = No se pudo guardar el archivo del grupo de repositorios: { $e }
rgroup-repo-group-file-can = No se puede leer este archivo de grupo de repositorios: { $e }
rgroup-repository-isn-t-in = Ese repositorio no está en el grupo de repositorios
rgroup-repository-has-no-git = Este repositorio no tiene dirección Git registrada; búscala tú y añade la carpeta.
rgroup-folder-already-has-folder = Ahí ya hay una carpeta con el mismo nombre; elige otro lugar.
rgroup-doesn-t-look-like = Eso no parece una dirección Git.
rgroup-choose-two-four-steps = Elige de dos a cuatro pasos para comparar.
rgroup-repository-isn-t-in-2 = Ese repositorio no está en el grupo de repositorios.
rgroup-isn-t-on-computer = { $name } no está en este equipo; clónalo primero.
rgroup-has-no-map-yet = { $name } aún no tiene mapa.
rgroup-s-map-can-t = No se puede leer el mapa de { $name }.
rgroup-system-map-needs-at = Un mapa del sistema necesita al menos dos repositorios con mapa. Añade primero repositorios al grupo; abre los que no tengan mapa y dibuja uno.
rgroup-system-map-thread-ended = El hilo del mapa del sistema terminó inesperadamente
rgroup-s-map-can-t-2 = No se puede leer el mapa de { $name }: { $e }
rgroup-s-map-isn-t = El mapa de { $name } no tiene el formato correcto: { $e }
rgroup-system-map-couldn-t = No se pudo guardar el mapa del sistema: { $e }

## Usage
usage-min-s = { $minutes } min { $seconds } s
usage-s = { $seconds } s
usage-took = tardó { $time }
usage-text = { $actions ->
    [one] { $actions } acción
   *[other] { $actions } acciones
}
usage-text-2 = { $calls ->
    [one] { $calls } llamada
   *[other] { $calls } llamadas
}
usage-tokens-in-from-cache = { $token_count } tokens de entrada ({ $token_count2 } desde la caché)
usage-tokens-in = { $token_count } tokens de entrada
usage-tokens-from-cache = { $token_count } tokens desde la caché
usage-tokens-out = { $token_count } tokens de salida
usage-min = { $minutes } min
usage-h = { $hours } h
usage-h-min = { $hours } h { $minutes } min
usage-about-tokens = unos { $about } tokens

## Source links
srcl-source-file-can-t = No se encuentra el archivo fuente { $file }
srcl-line-number-too-large = El número de línea es demasiado grande
srcl-line-number-outside-current = El número de línea está fuera del archivo actual.
srcl-setting-defined-in-several = El ajuste está definido en varios lugares, así que no se puede saber su línea de origen.
srcl-setting-can-t-be = No se encuentra el ajuste en el archivo actual.
srcl-file-outside-worktree = El archivo está fuera del worktree
srcl-symbol-matches-in-current = El símbolo { $symbol } coincide con { $rows_count ->
    [one] { $rows_count } lugar
   *[other] { $rows_count } lugares
} en el archivo actual.
srcl-function-s-place-in = No se encuentra el lugar de esta función en el código.
srcl-code-changed-while-finding = El código cambió mientras se buscaba; vuelve a intentarlo.
srcl-vs-code-can-t = No se encuentra VS Code. Instala VS Code y vuelve a intentarlo.
srcl-finding-current-source = Buscando la fuente actual…
srcl-source-finding-thread-has = El hilo de búsqueda de la fuente se ha cerrado
srcl-source-file-has-been = El archivo fuente se ha eliminado
srcl-copied = { $location } copiado
srcl-opened = { $location } abierto

## Pre checks
hchecks-agent = Este agente
hchecks-can-t-change-code = { $name } aún no puede cambiar código en este equipo: su aislamiento de archivos no se ha verificado, así que la comprobación lo detendrá. Usa Codex para implementar.
hchecks-claude-code-looks-only = Claude Code solo mira la nota de entrega, los cambios y los resultados de pruebas que se le envían, y no abre la carpeta del código. Este equipo debe tener la sesión de Claude iniciada y ejecutar el proxy de seguridad de Claude (Claude Proxy Guard).
hchecks-claude-code-looks-only-unix = Claude Code solo mira la nota de entrega, los cambios y los resultados de pruebas que se le envían, y no abre la carpeta del código. Este equipo debe tener la sesión de Claude iniciada.
hchecks-gemini-looks-only-at = Gemini solo mira la nota de entrega, los cambios y los resultados de pruebas que se le envían; no puede usar ninguna herramienta y no abre la carpeta del código.
hchecks-checking-permissions-on-computer = Comprobando los permisos en este equipo.
hchecks-check-permissions-on-computer = Comprueba primero los permisos en este equipo.
hchecks-treview-by-person = { $role }	revisión · por una persona
hchecks-t-no-agent-set = { $role }	{ $part } · sin agente asignado
hchecks-tsees-only-what-s = { $role }	solo ve lo que se envía · { $actual } · solo se envían la nota de entrega, los pasos elegidos, los cambios de este rol y los resultados de las pruebas obligatorias; no puede usar herramientas
hchecks-tthis-kind-review-can = { $role }	este tipo de revisión no se puede usar ahora: { $e }
hchecks-version-unknown = versión desconocida
hchecks-t-usable-t = { $role }	{ $part } · { $name } { $model } · utilizable	{ $version } · { $detail }
hchecks-t-blocked-t = { $role }	{ $part } · { $name } { $model } · bloqueado: { $detail }	{ $version }
hchecks-preview-thread-was-interrupted = El hilo de vista previa se interrumpió
hchecks-pre-check-thread-has = El hilo de comprobación previa se ha cerrado.

## Session
hsession-older-project-preferences-couldn = No se pudieron leer las preferencias antiguas del proyecto: { $e }
hsession-project-preferences-couldn-t = No se pudieron leer las preferencias del proyecto: { $e }
hsession-map-activity-waiting-for = No se puede leer la actividad del mapa que espera revisión: { $e }
hsession-recent-projects-couldn-t = No se pudieron guardar los proyectos recientes: { $e }
window-state-unsaved = Este mapa tiene cambios sin guardar
window-state-conflict = Otra ventana modificó la misma orden o comando de prueba. Se conservó la versión guardada. Cancele para copiar primero sus cambios.
window-state-unavailable = No se pudo guardar la configuración de la ventana de este mapa. Compruebe el acceso al archivo o cancele para copiar sus cambios.
window-state-discard = Descartar cambios sin guardar
hsession-orders-changed = Las tareas seleccionadas han cambiado. Revisa la lista actualizada antes de continuar.
hsession-uncertain-target = Cambió la ubicación del código de { $id }. Guarda tus notas, quita la referencia anterior y vuelve a seleccionar el destino.
hsession-preferences-conflict = Otra ventana cambió los mismos datos. Copia los cambios que quieras conservar. Vuelve a abrir el mapa actual para descartar los cambios sin guardar.
hsession-project-preferences-couldn-t-2 = No se pudieron guardar las preferencias del proyecto: { $e }
hsession-task-can-t-be = No se encuentra esta tarea; actualiza la lista de tareas.
hsession-project-s-tasks-couldn = No se pudieron leer las tareas del proyecto; actualiza y vuelve a intentarlo
hsession-current-map-couldn-t = No se pudo leer el mapa actual
hsession-map-has-changed-open = El mapa ha cambiado; vuelve a abrirlo antes de corregir el mapa
hsession-map-do-item-couldn = No se pudo guardar el pendiente del mapa; vuelve a intentarlo
hsession-what-you-selected-no = Lo que seleccionaste ya no está en el mapa; vuelve a seleccionar.
hsession-frozen-waiting-for-you = { $task_name } está congelada y espera a que la inicies.

## Workspace agents
hagents-what-agent-said-about = Lo que el agente dijo de sí mismo, sin comprobar
hagents-submitted-map-proposal = Envió una propuesta de mapa
hagents-reported-interface-evidence = Informó evidencias de interfaz
hagents-reported-test-results = Informó resultados de pruebas
hagents-earlier-record-not-checked = Un registro anterior, no comprobado ahora
hagents-round = Ronda { $round }

## Service: task_info
task-info-task-root-folder-can = No se encuentra la carpeta raíz de tareas
task-info-older-task-isn-t = La tarea anterior no está en el proyecto actual
task-info-task-reading-thread-has = El hilo de lectura de tareas ha terminado.
task-info-frozen-prompt-settings = { $stage_name } · prompt y ajustes congelados
task-info-task-s-round-has = La ronda de la tarea ha cambiado; vuelve a abrirla.
task-info-phase-can-t-be = No se encuentra esta fase; actualiza las tareas.

## Service: dispatch/review
dispatch-review-file-isn-t-among = Este archivo no está entre los que se pueden elegir.
dispatch-review-several-phases-picked-map = Varias fases eligieron este mapa; quítalo de las otras fases o asígnalas por separado
dispatch-review-project-has-uncommitted-changes = El proyecto tiene cambios sin commit. Haz un commit o deshazlos antes de asignar.
dispatch-review-choose-agent-implements = { $role }: elige el agente que implementa.
dispatch-review-choose-how-s-reviewed = { $role }: elige cómo se revisa.
dispatch-review-enter-review-model-or = { $role }: escribe el modelo de revisión o cámbialo a revisión manual.
dispatch-review-review-implementation-use-same = { $role }: la revisión y la implementación usan el mismo modelo, así que no es una revisión independiente. Elige otro modelo de revisión o revisa a mano.
dispatch-review-tick-at-least-one = { $name }: marca al menos un archivo que pueda cambiar.

## Service: next
next-round-has-already-passed = Esta ronda ya pasó la revisión
next-phase-has-already-delivered = Esta fase ya entregó
next-run-didn-t-end = Una ejecución no terminó con normalidad; elige primero «Comprobar ejecuciones sin terminar»
next-task-has-stopped-start = La tarea se detuvo; empieza una nueva ronda para continuar
next-finish-phase-depends-on = Termina primero la fase de la que depende
next-can-be-reviewed-once = Se puede revisar cuando todas las fases hayan entregado

## Service: map_updates
map-updates-map-update-agent-handed = La actualización del mapa que entregó el agente contiene algo que la aplicación no puede leer. Pide al agente que ejecute la comprobación y corrija hasta que pase, y que luego la entregue.
map-updates-changed = El mapa o la actualización propuesta ha cambiado. Vuelve a revisar el contenido.
map-updates-no-map-update-waiting = Ninguna actualización del mapa espera revisión
map-updates-after-accepting-map-check = Tras aceptarla, la comprobación del mapa falla: { $first }
map-updates-map-update-agent-handed-2 = La actualización del mapa que entregó el agente no es JSON completo; hay un error cerca de la línea { $line }. Pide al agente que lo corrija y que luego la entregue.
map-updates-what-agent-handed-in = Lo que entregó el agente no es un mapa: no tiene lista de secciones. Pide al agente que copie el mapa como dice la orden y que luego lo cambie.
map-updates-map-update-agent-handed-3 = La actualización del mapa que entregó el agente no pasó la comprobación ({ $found_count ->
    [one] { $found_count } lugar
   *[other] { $found_count } lugares
}), por ejemplo: { $first }. Pide al agente que ejecute la comprobación y corrija hasta que pase, y que luego la entregue.

## Service: dispatch/scope
dispatch-scope-file-scope-must-be = El alcance de archivos debe contener archivos relativos al repositorio, sin rutas superiores.
dispatch-scope-parent-folder-missing = Falta la carpeta superior
dispatch-scope-new-file-s-parent = La carpeta superior del nuevo archivo debe existir y poder verificarse
dispatch-scope-new-file-s-parent-2 = La carpeta superior del nuevo archivo está fuera del repositorio.
dispatch-scope-work-can-t-be = No se puede asignar trabajo a esta carpeta.
dispatch-scope-file-name-missing = Falta el nombre de archivo
dispatch-scope-code-scope-has-absolute = El alcance de código tiene una ruta absoluta o superior.
dispatch-scope-code-location-outside-repository = La ubicación del código está fuera del repositorio
dispatch-scope-code-location-can-t = La ubicación del código { $name } no se puede asignar

## Service: dispatch/freeze
dispatch-freeze-scope-map-covers-has = El alcance que cubre el mapa ha cambiado; vuelve a revisarlo.
dispatch-freeze-roles-have-changed-review = Los roles han cambiado; vuelve a revisarlo.
dispatch-freeze-some-files-weren-t = Algunos archivos no se te mostraron en la hoja de revisión; vuelve a revisarlo.
dispatch-freeze-required-tests-set-by = Las pruebas obligatorias fijadas por el mapa no se pueden quitar. Para cambiarlas, cambia primero el mapa.
dispatch-freeze-do-items-roles-branch = Los pendientes, los roles, la rama o el mapa han cambiado; vuelve a revisarlo.
dispatch-freeze-review-sheet-doesn-t = La hoja de revisión ya no coincide con la situación actual; vuelve a revisarla antes de asignar.
dispatch-freeze-worktree-kept-at = { $e }. El worktree se conserva en { $folder }

## Service: decisions
decisions-phase = esta fase
decisions-question-waiting-for-your = Una pregunta espera tu respuesta
decisions-agent-asked-question-needs = Un agente hizo una pregunta y necesita más información tuya.
decisions-map-differences-waiting-for = Diferencias del mapa esperando revisión
decisions-check-proposal-s-changes = Revisa los cambios de la propuesta y decide si la apruebas.
decisions-version-plan-has-work = La versión { $version } del plan tiene elementos de trabajo en la lista de pendientes, esperando que los revises y asignes
decisions-version-plan-isn-t = La versión { $version } del plan aún no está en la lista de pendientes

## Service: drill/layers
drill-layers-step-no-longer-on = Ese paso ya no está en el mapa. Vuelve al mapa y míralo.
drill-layers-stage-no-longer-on = Esa sección ya no está en el mapa. Vuelve al mapa y míralo.
drill-layers-interface-no-longer-on = Esa interfaz ya no está en el mapa. Vuelve al mapa y míralo.
drill-layers-not-on-map = No está en el mapa
drill-layers-function-can-t-be = Esta función ya no se encuentra en el código; puede que se haya renombrado o movido. Sube un nivel y mira.
drill-layers-level-isn-t-recognized = Este nivel no se reconoce. Vuelve al mapa e inténtalo de nuevo.

## Service: code_facts
code-facts-code-reading-component-installed = No se encuentra el componente de lectura de código instalado con Coevon. Reinstala y vuelve a intentarlo.
code-facts-project-s-code-folder = No se puede leer la carpeta de código del proyecto. Comprueba el acceso a la carpeta seleccionada y a su repositorio Git.
code-facts-code-folder-has-index = La carpeta de código tiene un índice que dejó otra herramienta; bórralo y vuelve a intentarlo.
code-facts-reading-code-was-cancelled = Se canceló la lectura del código.
code-facts-reading-code-timed-out = La lectura del código superó el tiempo. Pasa con proyectos muy grandes; vuelve a intentarlo más tarde.
code-facts-code-couldn-t-be = No se pudo leer todo el código; vuelve a intentarlo más tarde.

## Service: chat/proposals
chat-proposals-version-plan-doesn-t = Esa versión del plan no existe
chat-proposals-there-s-newer-version = Hay una versión más reciente del plan; vuelve a revisarla.
chat-proposals-business-plan-missing = Falta el plan de negocio
chat-proposals-add-steps-context-make = Añade pasos al contexto y haz un nuevo plan técnico; luego revísalo y asígnalo.
chat-proposals-question-doesn-t-lead = Una pregunta no lleva a una asignación.

## Service: map_watch
map-watch-outside-change-can-t = No se puede volver a leer el cambio externo, así que se sigue mostrando el mapa leído la última vez. { $e }
map-watch-outside-change-switched-map = Un cambio externo cambió el espacio de trabajo del mapa; vuelve a abrir el proyecto para confirmarlo.
map-watch-loaded-map-changed-outside = Cargado el mapa cambiado desde fuera.
map-watch-map-activity-waiting-for = {" "}No se pudo actualizar por ahora la actividad del mapa que espera revisión.

## Service: project/legacy
project-legacy-older-map-difference = Diferencia de mapa anterior { $d }
project-legacy-older-do-item = Pendiente anterior

## Service: extensions
extensions-no-such-extension = No existe esa extensión
extensions-extension-settings-couldn-t = No se pudieron guardar los ajustes de la extensión: { $e }

## Service: task_view/compare
task-view-compare-step-comparison-was-interrupted = Se interrumpió la comparación de pasos.
task-view-compare-steps-actually-changed-can = Ahora no se pueden comprobar los pasos realmente cambiados; actualiza la tarea y vuelve a intentarlo.

## Service: roles
roles-project-has-no-role = El proyecto no tiene el rol { $id }.
roles-roles-were-updated-from = Los roles se actualizaron desde otra ventana; cancela y vuelve a abrirlos.

## Service: dispatch/roles
dispatch-roles-no-team-roles = No hay roles de equipo
dispatch-roles-role-has-no-id = Un rol no tiene ID

## Service: repo_status
repo-status-git-status-thread-has = El hilo de estado de Git ha terminado

## Service: main
main-unrecognized-request = Solicitud no reconocida: { $e }

## Service: creating
creating-code-reading-thread-ended = El hilo de lectura del código terminó inesperadamente.

## Service: first_map
first-map-summary = Borrador elaborado a partir del código: { $stages ->
    [one] { $stages } sección
    [many] { $stages } secciones
   *[other] { $stages } secciones
}, { $steps ->
    [one] { $steps } paso
    [many] { $steps } pasos
   *[other] { $steps } pasos
}. Nadie lo ha revisado todavía.
first-map-summary-reviewed = Mapa elaborado a partir del código: { $stages ->
    [one] { $stages } sección
    [many] { $stages } secciones
   *[other] { $stages } secciones
}, { $steps ->
    [one] { $steps } paso
    [many] { $steps } pasos
   *[other] { $steps } pasos
}. La revisión ha terminado.
first-map-version = Borrador
first-map-stage-and-more = { $name } y más
first-map-title-in = { $title } ({ $place })
first-map-list-sep = ,{" "}
first-map-lane-main = Programa principal
first-map-lane-isr = Interrupciones
first-map-lane-task = Tareas e hilos
first-map-lane-timer = Temporizadores
first-map-lane-frame = Bucle de fotogramas
first-map-lane-host = Puntos de extensión del anfitrión
first-map-context-entry = punto de entrada
first-map-context-isr = interrupción
first-map-context-callback = función de retorno de interrupción
first-map-context-task = tarea o hilo
first-map-context-timer = temporizador
first-map-context-frame = bucle de fotogramas
first-map-context-host = punto de extensión del anfitrión
first-map-more-files = { $count } archivos, entre ellos { $file }
first-map-more-files-detail = Explora estos archivos a partir de { $names }. Se indica una función por archivo. El orden no implica una cadena de llamadas.
first-map-step-where = En { $file }, línea { $line }.{" "}
overview-choose-folder = Elige una carpeta para abrir su mapa
overview-folder-only = Este paso abarca archivos de la carpeta actual. Abre un archivo desde su ubicación en el código.
overview-no-index = Esta vista no tiene índice de funciones. Abre un submapa para ver las funciones y los cambios.
overview-summary = El árbol contiene { $files } archivos y { $dirs } subcarpetas. Los enlaces muestran las reglas de Kbuild. Abre una carpeta para explorarla.
overview-summary-folders = La carpeta contiene { $files } archivos y { $dirs } subcarpetas. Abre una carpeta para explorarla.
overview-empty-folder = Esta carpeta no tiene archivos que poner en un mapa.
overview-count = Archivos del grupo · { $files }
overview-lane = Árbol de código
overview-root = Archivos de la raíz
overview-core = Arranque y núcleo
overview-memory = Memoria y bibliotecas
overview-storage = Sistemas de archivos y E/S
overview-network = Redes
overview-devices = Controladores y audio
overview-arch = Arquitecturas y virtualización
overview-security = Seguridad y criptografía
overview-interfaces = Interfaces y ejemplos
overview-tools = Herramientas de desarrollo
overview-docs = Documentación y licencias
first-map-direct-call = Llamada directa
first-map-step-callers-none = No se encontraron llamadas a esta función
first-map-step-callers = Se llama a esta función desde { $count ->
    [one] { $count } punto
    [many] { $count } puntos
   *[other] { $count } puntos
}
first-map-step-callers-outside = Se llama a esta función desde { $count ->
    [one] { $count } punto
    [many] { $count } puntos
   *[other] { $count } puntos
}, con { $outside ->
    [one] { $outside } punto
    [many] { $outside } puntos
   *[other] { $outside } puntos
} en otras secciones
first-map-step-calls-none = ; no llama a ninguna otra función del proyecto.{" "}
first-map-step-calls = ; llama a { $names }.{" "}
first-map-step-calls-more = ; llama a { $count ->
    [one] { $count } función
    [many] { $count } funciones
   *[other] { $count } funciones
} en total, entre ellas { $names }.{" "}
first-map-step-scanned = El análisis la identificó como: { $kinds }.
first-map-module-found = El análisis detectó el uso de esta interfaz en { $count ->
    [one] { $count } punto
    [many] { $count } puntos
   *[other] { $count } puntos
} del código. Nadie la ha revisado todavía.
first-map-nothing-to-draw = No se encontró ninguna función que pudiera incluirse en el mapa. Es posible que el proyecto solo contenga pruebas, ejemplos o código en un lenguaje no compatible.
first-map-malformed = El formato del borrador es incorrecto: { $problem }
first-map-unchecked = El borrador no superó la comprobación del mapa: { $problems }
first-map-problems-sep = ;{" "}
first-map-none-passed = Ninguna función superó la comprobación del mapa, por lo que no se pudo crear el borrador.
first-map-still-problems = El borrador sigue teniendo problemas después de tres comprobaciones.

## Service: dispatch/prepare
dispatch-prepare-steps = pasos
dispatch-prepare-files = archivos
dispatch-prepare-another-task = otra tarea
dispatch-prepare-task-still-holds-finish = La tarea { $task } aún ocupa { $join }. Termínala o detenla primero, o quita la superposición.
dispatch-prepare-and = {" "}y{" "}
dispatch-prepare-map-has-changed-open = El mapa ha cambiado; vuelve a abrirlo antes de revisar.
dispatch-prepare-choose-at-least-one = Elige al menos un pendiente.
dispatch-prepare-plan-s-record-has = El registro del plan ha cambiado; vuelve a añadirlo a la lista de pendientes.
dispatch-prepare-original-approval-record-missing = Falta el registro de aprobación original
dispatch-prepare-difference-has-no-approval = La diferencia no tiene aprobación
dispatch-prepare-plan-s-history-doesn = El historial del plan no existe
dispatch-prepare-refers-older-plan-review = { $step } se refiere a un plan anterior; vuelve a revisar la última versión.
dispatch-prepare-drawing-map-fixing-map = Dibujar el mapa y corregir el mapa cambian cosas distintas; asígnalos por separado
dispatch-prepare-source-root-outside-worktree = La raíz de fuentes está fuera del worktree
dispatch-prepare-reviewed-business-plan-missing = Falta el plan de negocio revisado
dispatch-prepare-roles-goal-or-map = Los roles, el objetivo o la acción sobre el mapa han cambiado; vuelve a revisar el plan de negocio.
dispatch-prepare-work-item-isn-t = Este elemento de trabajo no puede cambiar el mapa.
dispatch-prepare-can-t-be-found = No se encuentra { $id } en el mapa
dispatch-prepare-has-no-code-scope = { $step } no tiene alcance de código que congelar; vincula primero una ubicación de código en el mapa.
dispatch-prepare-couldn-t-be-confirmed = No se pudo confirmar si esto cambiaría el mismo lugar que otra tarea: { $join }. Vuelve a intentarlo más tarde.
dispatch-prepare-chosen-steps-or-files = Los pasos o archivos elegidos los ocupa otra tarea; espera a que termine antes de asignar

## Round limits
limits-reached-actions = Se alcanzó el límite que fijaste: { $limit ->
    [one] { $limit } acción
   *[other] { $limit } acciones
}
limits-reached-minutes = Se alcanzó el límite que fijaste: { $limit ->
    [one] { $limit } minuto
   *[other] { $limit } minutos
}

## Runtime: run_host/redlines
redlines-checked-task-worktree-target = Comprobados el worktree de la tarea, la rama de destino y el mapa original
redlines-worktree-changed-during-read = El worktree cambió durante la revisión de solo lectura
redlines-waiting-for-independent-review = Esperando la revisión independiente
redlines-review-snapshot-doesn-t = La instantánea de revisión no coincide con el contenido actual
redlines-worktree-snapshots-before-after = Las instantáneas del worktree antes y después de la revisión coinciden
redlines-waiting-for-business-verdict = Esperando el veredicto de negocio
redlines-business-verdict-for-earlier = El veredicto de negocio es de una instantánea anterior
redlines-independent-review-passed = Revisión independiente aprobada
redlines-independent-review-sent-back = La revisión independiente lo devolvió
redlines-phase-has-no-frozen = Esta fase no tiene pruebas obligatorias congeladas
redlines-checked-host-s-report = Comprobados el informe y el código de salida del servicio en segundo plano
redlines-required-test-ended-with = Una prueba obligatoria terminó con un código de salida distinto de cero
redlines-test-report-command-round = Cambió el informe de pruebas, el comando, la ronda o la instantánea del worktree
redlines-test-running = La prueba se está ejecutando
redlines-test-was-interrupted-without = La prueba se interrumpió, sin un resultado completo
redlines-candidate-map-will-be = El mapa candidato se comprobará en la revisión
redlines-command-saved-waiting-run = Comando guardado, esperando para ejecutarse
redlines-checked-host-test-report = Comprobado el informe de pruebas del servicio en segundo plano vinculado a la revisión
redlines-snapshot-or-test-report = Cambió la instantánea o el informe de pruebas vinculado a la revisión
redlines-existing-test-evidence-has = Las evidencias de prueba existentes han caducado
redlines-host-test-evidence-missing = Faltan las evidencias de prueba del servicio en segundo plano
redlines-task-s-content-changed = El contenido de la tarea cambió durante la comprobación; actualiza Tareas.
redlines-review-verdict-for-earlier = El veredicto de revisión es de una instantánea anterior
redlines-phase-didn-t-pass = Una fase no pasó
redlines-waiting-for-phases-review = Esperando los veredictos de revisión de las fases
redlines-waiting-for-sign-off = Esperando un motivo de aprobación final escrito a mano
redlines-signed-off-with-reason = Aprobado con un motivo escrito a mano
redlines-item = Punto { $key }: { $text }. { $detail }
redlines-checked-frozen-role-scope = Comprobados el alcance congelado del rol y { $changes_count ->
    [one] { $changes_count } cambio neto
   *[other] { $changes_count } cambios netos
}
redlines-outside-frozen-scope = Fuera del alcance congelado: { $into_iter }
redlines-problem-found-in-check = Se encontró un problema en la comprobación tras la fusión
redlines-checked-at-final-review = Comprobado en la revisión final y la fusión
redlines-checked-at-final-review-2 = Comprobado en la revisión final

## Runtime: run_host/mod
mod-frozen-phase-missing = Falta la fase congelada
mod-scope-drawing-or-fixing = El alcance de dibujar o corregir el mapa ha cambiado; vuelve a revisarlo
mod-acceptance-conditions-numbers-or = Los números o el contenido de las condiciones de aceptación no coinciden; vuelve a revisarlo.
mod-task-root-folder-missing = Falta la carpeta raíz de tareas
mod-task-worktree-s-record = El registro del worktree de la tarea no coincide con la confirmación de asignación
mod-task-s-round-has = La ronda de la tarea ha cambiado; compruébala antes de seguir.
mod-not-valid-task-folder = No es una carpeta de tarea válida
mod-task-was-reverted = La tarea se revirtió
mod-external-map-was-applied = El mapa externo se aplicó y la tarea ha terminado
mod-task-merged = La tarea está fusionada { $as_str }
mod-original-map-changed-after = El mapa original cambió después de confirmar; vuelve a revisarlo: { $original }
mod-phase-isn-t-in = La fase { $id } no está en el plan congelado
mod-task-has-passed-review = La tarea ha pasado la revisión; lo que pasó la revisión no se puede cambiar.
mod-task-worktree-changed-since = El worktree de la tarea cambió desde que se mostró; vuelve a comprobarlo.
mod-material-review-session = Sesión de revisión con materiales { $session_id }
mod-round-has-already-passed = Esta ronda ya pasó la revisión. Vuelve a revisar lo que se fusionará; no hace falta volver a implementar
mod-task-has-stopped-current = La tarea se detuvo; se conserva el worktree actual
mod-worktree-changed-while-recording = El worktree cambió mientras se registraban los cambios de la fase
mod-task-map-isn-t = El mapa de la tarea no es válido: { $e }
mod-map-from-before-fix = No se pudo leer el mapa de antes de la corrección
mod-original-map-isn-t = El mapa original no es válido
mod-candidate-map-isn-t = El mapa candidato no es válido
mod-not-every-approved-map = No se aplicaron todas las diferencias de mapa aprobadas: { $json }
mod-item-content-changed-review = Punto { $key }: el contenido cambió; vuelve a revisarlo.
mod-frozen-phase-input-missing = Falta la entrada congelada de la fase
mod-content-differs-from-proof = El contenido difiere de la prueba que revisó el usuario
mod-worktree-changed-during-review = El worktree cambió durante la revisión
mod-review-receipt-missing = Falta el recibo de revisión

## Runtime: run_host/revert
revert-revert-form-changed-prepare = El formulario de reversión cambió; vuelve a prepararlo
revert-revert-content-in-temporary = No se puede comprobar el contenido de la reversión en el worktree temporal
revert-target-branch-couldn-t = La rama de destino no pudo avanzar rápido; comprueba la copia de trabajo y vuelve a prepararla
revert-revert-content-in-target = Hay que volver a comprobar el contenido de la reversión en la copia de trabajo de destino
revert-revert-commit-has-landed = El commit de reversión llegó a la rama de destino; aún hay que comprobar la reversión. { $reason }
revert-task-s-merge-record = No se puede leer el registro de fusión de la tarea
revert-task-s-commit-record = No se puede comprobar el registro de commits de la tarea
revert-merge-didn-t-land = Esta fusión no llegó a la rama de destino, así que no hace falta revertirla
revert-task-has-no-merge = Esta tarea aún no tiene registro de fusión
revert-merge-has-already-been = Esta fusión ya se revirtió
revert-checkable-merge-commit-missing = Falta un commit de fusión comprobable
revert-merge-record-doesn-t = El registro de fusión no coincide con el destino de la asignación
revert-external-map-s-merge = No se puede leer el registro de confirmación de fusión del mapa externo
revert-map-check-record-applied = Falta el registro de comprobación del mapa aplicado en ese momento
revert-external-map-doesn-t = El mapa externo no coincide con el registro de confirmación de fusión
revert-map-backup-from-before = Falta la copia del mapa de antes de la fusión
revert-target-branch-s-current = El historial actual de la rama de destino no tiene este commit de fusión
revert-earlier-revert-confirmation-can = No se puede comprobar la confirmación de reversión anterior
revert-task-has-another-action = Esta tarea tiene otra acción en curso; prepara la reversión más tarde
revert-landed-revert-commit-s = No se puede leer el mensaje del commit de reversión que llegó
revert-revert-commit-has-landed-2 = El commit de reversión llegó a la rama de destino; hay que volver a comprobar los archivos de la copia de trabajo de destino
revert-task-has-another-action-2 = Esta tarea tiene otra acción en curso; confirma la reversión más tarde
revert-revert-confirmation-couldn-t = No se pudo escribir la confirmación de reversión en el registro de la tarea
revert-revert-has-landed-but = La reversión llegó, pero no se pudo escribir el resultado en el registro de la tarea. Vuelve a prepararla y compruébala
revert-reason-for-refusing-couldn = { $reason }. No se pudo escribir el motivo del rechazo en el registro de la tarea

## Runtime: integration
integration-target-branch-or-head = La rama de destino o HEAD cambió. Se esperaba { $target } @ { $expected }, se encontró { $branch } @ { $head }
integration-target-workspace-has = El espacio de trabajo de destino tiene { $paths_count ->
    [one] { $paths_count } ruta sin commit
   *[other] { $paths_count } rutas sin commit
}. { $names }
integration-path-outside-scope = Ruta fuera del alcance
integration-file-type-or-content = No se puede comprobar el tipo o el contenido del archivo dentro del worktree
integration-current-review-receipt-missing = Falta el recibo de revisión actual
integration-task-target-branch-or = La tarea, la rama de destino o la ronda de revisión no coinciden
integration-review-receipt-has-expired = El recibo de revisión ha caducado
integration-external-map-has-no = El mapa externo no tiene permiso congelado, o su original cambió
integration-task-folder-missing = Falta la carpeta de la tarea
integration-another-merge-under-way = Hay otra fusión en curso
integration-review-sheet-changed-or = La hoja de revisión cambió o falta el mensaje de commit
integration-task-branch-changed = La rama de la tarea cambió
integration-review-tick-confirm-external = Revisa y marca para confirmar por separado las diferencias del mapa externo
integration-there-are-no-changes = No hay cambios que fusionar
integration-external-map-s-review = La revisión del mapa externo ha caducado
integration-task-branch-has-moved = La rama de la tarea se ha apartado de la línea base congelada
integration-worktree-changed-before-committing = El worktree cambió antes de hacer el commit
integration-files-changed-after-staging = Los archivos cambiaron después de prepararlos; vuelve a revisarlos
integration-commit-hook-changed-content = El contenido o el historial del commit difiere de lo revisado. Vuelve a revisarlo antes de fusionar.
integration-committed-but-task-worktree = Commit creado, pero el worktree de la tarea aún tiene cambios
integration-git-checkout-filter-would = Un filtro de checkout de Git cambiaría el contenido revisado de { $file }; vuelve a revisarlo en la forma de la copia de trabajo de destino
integration-target-workspace-s-file = Hay que volver a comprobar el contenido de los archivos del espacio de trabajo de destino. { $path }
integration-code-merged-external-map = El código está fusionado; el mapa externo aún no está actualizado. { $reason }

## Runtime: run_host/revert/checkout
revert-checkout-commit-history-can-t = No se puede comprobar el historial de commits
revert-checkout-commit-history-in-repository = No se puede comprobar el historial de commits del repositorio
revert-checkout-current-checkout-isn-t = La copia de trabajo actual no está en la rama de destino de esta fusión
revert-checkout-target-workspace-can-t = No se puede comprobar el espacio de trabajo de destino
revert-checkout-target-workspace-has = El espacio de trabajo de destino tiene { $dirty_count ->
    [one] { $dirty_count } archivo sin commit
   *[other] { $dirty_count } archivos sin commit
}
revert-checkout-target-branch-s-current = No se puede comprobar el commit actual de la rama de destino
revert-checkout-files-revert-touches-can = No se pueden leer los archivos que toca la reversión
revert-checkout-file-name-can-t = No se puede mostrar un nombre de archivo, así que no se puede confirmar la reversión
revert-checkout-revert-s-temporary-folder = No se puede crear la carpeta temporal de la reversión
revert-checkout-temporary-worktree-s-path = No se puede leer la ruta del worktree temporal
revert-checkout-revert-s-temporary-worktree = No se puede crear el worktree temporal de la reversión
revert-checkout-merge-commit-doesn-t = El commit de fusión no coincide con la línea base de la asignación
revert-checkout-external-map-s-merge = No se puede comprobar la base de fusión del mapa externo
revert-checkout-merge-commit-can-t = No se puede comprobar el commit de fusión
revert-checkout-merge-s-range-can = No se puede comprobar el rango de la fusión
revert-checkout-merge-s-linear-commit = No se puede comprobar el rango lineal de commits de esta fusión
revert-checkout-revert-commit-couldn-t = No se pudo crear el commit de reversión; comprueba el contenido de la reversión y los ajustes de commit de este equipo
revert-checkout-files-revert-touches-can-2 = No se pueden comprobar los archivos que toca la reversión
revert-checkout-revert-conflicts-with-later = La reversión choca con cambios posteriores; comprueba los archivos en conflicto
revert-checkout-revert-commit-can-t = No se puede comprobar el commit de reversión
revert-checkout-later-commits-conflicting-files = No se pueden comprobar los commits posteriores de los archivos en conflicto
revert-checkout-conflicting-files-commit-record = El registro de commits de los archivos en conflicto está incompleto

## Runtime: lib
lib-task-baseline-or-implementing = Falta la tarea, la línea base o el rol que implementa
lib-phase-or-role-settings = Faltan los ajustes de la fase o del rol
lib-implementing-role-can-t = El rol que implementa no puede revisarse a sí mismo de forma independiente
lib-dispatch-scope-must-use = El alcance de la asignación debe usar nombres de archivo relativos al repositorio
lib-phase-dependencies-have-cycle = Las dependencias de las fases forman un ciclo o se refieren a una fase desconocida
lib-unknown-phase = Fase desconocida
lib-task-isn-t-ready = La tarea no está lista, o el worktree ya tiene un escritor
lib-dependency-hasn-t-delivered = Una dependencia aún no ha entregado
lib-no-matching-active-phase = No hay ninguna fase activa ni evidencia de entrega que coincida
lib-what-was-actually-written = Lo que realmente se escribió sale del alcance de esta fase
lib-stop-current-writer-first = Detén primero al escritor actual
lib-all-implementation-handovers-must = Primero deben terminar toda la implementación y todos los relevos
lib-review-identity-read-only = La identidad de revisión, la instantánea de solo lectura o las evidencias no coinciden
lib-reviews-aren-t-all = Aún no han llegado todas las revisiones
lib-net-changes-go-outside = Los cambios netos salen del alcance
lib-review-didn-t-pass = La revisión no pasó, caducó o le faltan pruebas obligatorias

## Runtime: run_host/map_work
map-work-there-s-already-map = Ya hay un trabajo de dibujo del mapa
map-work-there-s-already-map-2 = Ya hay un trabajo de corrección del mapa
map-work-draw-architecture-map = Dibujar el mapa de arquitectura
map-work-update-map-match-code = Actualizar el mapa: { $steps_count ->
    [one] { $steps_count } paso no coincide
   *[other] { $steps_count } pasos no coinciden
} con el código
map-work-delivery-includes-steps-outside = La entrega incluye pasos fuera del alcance de esta corrección
map-work-map-has-no-stages = El mapa no tiene secciones
map-work-step-has-no-id = Un paso no tiene ID
map-work-fixing-map-must-keep = Corregir el mapa debe conservar los ID de los pasos; un paso eliminado tiene que decir adónde fue
map-work-step-change-no-longer = Un paso que hay que cambiar ya no está en el mapa candidato
map-work-map-s-retirement-record = El registro de retirados del mapa no es válido
map-work-deleted-step-must-move = Un paso eliminado debe pasar al registro de retirados y decir adónde fue
map-work-map-fix-goes-beyond = La corrección del mapa va más allá de los pasos listados

## Runtime: run_host/worktask
worktask-not-valid-checkpoint-number = Número de punto de control no válido
worktask-task-round-has-no = Esta ronda de la tarea no tiene ese punto de control
worktask-checkpoint-file-missing = Falta el archivo del punto de control
worktask-checkpoint-file-changed = El archivo del punto de control cambió
worktask-worktree-changed-while-taking = El worktree cambió mientras se tomaba el punto de control
worktask-not-valid-checkpoint-file = Archivo de punto de control no válido
worktask-checkpoint-numbers-are-used = Se agotaron los números de punto de control
worktask-unknown-watch-state = Estado de vigilancia desconocido
worktask-read-path-outside-task = La ruta leída está fuera del worktree de la tarea
worktask-worktree-changed-while-watching = El worktree cambió durante la vigilancia
worktask-worktree-changed-while-checking = El worktree cambió mientras se comprobaba la revisión

## Runtime: run_host/handoff
handoff-hand-over-needs-new = Un relevo necesita un modelo nuevo y una nota de relevo
handoff-only-stopped-task-or = Solo se puede relevar una tarea detenida o una cuya fase se devolvió
handoff-unknown-implementation-phase = Fase de implementación desconocida
handoff-model-effort-haven-t = El modelo y el esfuerzo no han cambiado; usa Continuar
handoff-hand-over-runner-same = El ejecutor del relevo es el mismo que el modelo de revisión independiente congelado
handoff-no-delivery-yet = Aún no hay entrega
handoff-frozen-task-missing = Falta la tarea congelada
handoff-hand-over-file-name = El nombre del archivo de relevo no es válido
handoff-hand-over-settings-path = La ruta de los ajustes de relevo no es válida
handoff-hand-over-settings-don = Los ajustes de relevo no coinciden con el recibo congelado

## Runtime: acceptance
acceptance-review-verdict-includes-items = El veredicto de revisión incluye puntos fuera del alcance de esta fase.
acceptance-item-verdict-given-twice = Punto { $key }: el veredicto se da dos veces.
acceptance-item-enter-review-reason = Punto { $key }: escribe el motivo de la revisión.
acceptance-item-review-verdict-missing = Punto { $key }: falta el veredicto de revisión.
acceptance-each-acceptance-condition-can = Cada condición de aceptación solo puede tener un motivo de aprobación final.
acceptance-phase-judged-not-passed = Una fase lo consideró no aprobado.
acceptance-phase-still-has-no = Una fase aún no tiene veredicto de revisión.
acceptance-every-phase-judged-not = Todas las fases lo consideraron no aplicable o no pudieron verificarlo; escribe un motivo de aprobación final.
acceptance-passed-no-sign-off = Pasó; no hace falta motivo de aprobación final.
acceptance-signed-off-reason-recorded = Aprobado; el motivo queda registrado.
acceptance-item = Punto { $key }: { $problem }
acceptance-sign-off-reasons-include = Los motivos de aprobación final incluyen puntos ajenos a esta tarea.

## Runtime: run_host/external
external-external-map-mark-doesn = Esta marca de mapa externo no pertenece al proyecto actual
external-external-map-over-material = El mapa externo supera el límite de este material; divídelo o edita a mano la copia de la tarea
external-external-map-delivery-over = La entrega del mapa externo supera el límite de tamaño
external-external-map-delivery-s = El JSON de la entrega del mapa externo no es válido. { $e }
external-external-map-delivery-s-2 = Falta la nota de la entrega del mapa externo
external-external-map-delivery-missing = A la entrega del mapa externo le falta el objeto de parche acordado
external-external-map-patch-can = El parche del mapa externo no puede cambiar el espacio de trabajo ni la versión del formato
external-external-map-copy-changed = La copia del mapa externo cambió

## Runtime: run_host/exchange
exchange-external-system-s-name = El nombre del sistema externo no es válido
exchange-enter-external-task-number = Escribe el número de la tarea externa o su enlace web
exchange-external-link-isn-t = El enlace externo no tiene el formato correcto
exchange-external-link-must-be = El enlace externo debe ser la dirección de una página de tarea, sin credenciales ni parámetros de consulta
exchange-external-number-has-characters = El número externo tiene caracteres no válidos
exchange-external-reference-isn-t = La referencia externa no está vinculada a una tarea de este proyecto, o hay demasiadas
exchange-each-task-keeps-at = Cada tarea guarda como máximo 64 referencias externas

## Runtime: limits
limits-enter-whole-number-from = Escribe un número entero de 1 a 4294967295 para el límite; déjalo vacío para no tener límite.
limits-enter-whole-number-above = Escribe un número entero mayor que cero para el límite; déjalo vacío para no tener límite.

## Runtime: run_host/diff
diff-not-valid-phase-file = No es un archivo de fase válido
diff-not-valid-phase-changes = No es un archivo de cambios de fase válido
diff-phase-s-changes-don = Los cambios de la fase no coinciden con el recibo del servicio en segundo plano

## Runtime: run_host/review/required
review-required-map-check-run-by = La comprobación del mapa la ejecuta el servicio en segundo plano; no hace falta definir ningún comando
review-required-result-required-test-has = El resultado de la prueba obligatoria { $name } ha caducado: el worktree cambió después de ejecutarla. Vuelve a ejecutar la prueba y luego inicia la revisión.
review-required-required-test-has-no = La prueba obligatoria { $name } aún no tiene un resultado utilizable. Ejecuta primero la prueba y luego inicia la revisión.

## Runtime: run_host/review
review-phase-s-changes-for = Los cambios de esta fase para la revisión con materiales superan 96 KiB; divide la fase o elige una revisión que pueda mirar el propio worktree
review-external-map-s-differences = Las diferencias del mapa externo superan el límite de materiales; revisa a mano o divide la fase
review-give-valid-verdict-reason = Da un veredicto y un motivo válidos para cada condición de aceptación de esta fase.

## Runtime: run_host/integrate
integrate-writing-task-log-failed = { $err }; falló la escritura del registro de la tarea: { $store }
integrate-git-operation-done-but = { $reason }; la operación de Git está hecha, pero falló la escritura del registro de la tarea: { $error }
integrate-external-map-updated-backup = El mapa externo está actualizado, copia { $backup }; falló la escritura del registro: { $error }

## Runtime: integration/proof
integration-proof-file-path-isn-t = La ruta del archivo no está en UTF-8

## Map check
check-needs-list-text = { $k } necesita una lista de textos
check-needs-non-empty-text = { $k } necesita un texto no vacío
check-outside-source-root = { $id }: fuera de la raíz de fuentes { $file }
check-file-not-found = { $id }: no se encuentra el archivo { $file }
check-can-t-be-found = { $id }: no se encuentra { $join } en { $file } ({ $anchor })
check-criteria-accepts-only-io = criteria solo acepta io, invariants, budget, red_lines
check-needs-file-symbol = necesita archivo:símbolo · { $r }
check-function-both-belongs-flow = Una función pertenece al flujo y a la vez está marcada fuera de él: { $r }
check-decision-needs-valid-step = Una decisión necesita un ID de paso válido
check-map-has-no-steps = El mapa aún no tiene pasos
check-role-agent-can-only = Rol { $id }: el agente solo puede ser codex, claude o gemini
check-role-hand-over-document = Rol { $id }: el documento de relevo { $brief } no existe
check-project-project-name-missing = Falta project (el nombre del proyecto)
check-code-root-doesn-t = La raíz del código no existe: { $root }
check-module-id-can-use = El ID de módulo «{ $id }» solo puede usar minúsculas, dígitos y guiones
check-module-id-used-twice = El ID de módulo { $id } se usa dos veces
check-module-has-no-name = El módulo { $id } no tiene nombre
check-stage-id-must-be = El ID de sección «{ $sid }» debe ser una o dos letras mayúsculas
check-stage-id-used-twice = El ID de sección { $sid } se usa dos veces
check-stage-has-no-name = La sección { $sid } no tiene nombre
check-stage-s-isn-t = { $k } { $shown } de la sección { $sid } no está en { $group }
check-step-id-must-start = El ID de paso «{ $id }» debe empezar por la letra de su sección, { $sid }, seguida de un número
check-step-id-used-twice = El ID de paso { $id } se usa dos veces
check-step-id-retired-can = El ID de paso { $id } está retirado y no se puede volver a usar
check-has-no = { $id } no tiene { $k }
check-has-no-code-location = { $id } no tiene ubicación de código (code)
check-module-which-refers-isn = El módulo { $mid }, al que se refiere { $id }, no está en modules
check-in-isn-t-stage = { $end } «{ $id }» en { $k } no es un ID de sección, paso ni módulo
check-module-s-via-isn = via «{ $v }» del módulo { $id } no es un ID de módulo
check-history-entry-needs-object = Una entrada del historial necesita un objeto y una lista de ID
check-in-change-record-isn = { $id }, en el registro de cambio { $txt }, no está en el mapa
check-module = Módulo { $id }
check-settings-source-outside-source = settings_source está fuera de la raíz de fuentes: { $file }
check-file-in-settings-source = Un archivo de settings_source no existe: { $file }
check-setting-can-t-be = { $id }: no se encuentra el ajuste { $k } en { $files }
check-incomplete = Comprobación del mapa incompleta
check-source-changed = Se modificaron archivos durante la comprobación. Guarda los cambios y vuelve a intentarlo.
check-structure-check-passed-older =
    La comprobación de estructura se ha superado. Las ubicaciones de código antiguas se someten a una comprobación de compatibilidad; ejecuta «anchors status» para ver los anclajes sin verificar.
    {""}
check-map-code-don-t =
    El mapa y el código no coinciden:
    {""}

## Map updates (service)
update-text = { $label }: { $shown }
update-cleared = { $label }: (borrado)
update-name = Nombre
update-where = Dónde
update-handoff = Traspaso
update-handoff-note = Nota de traspaso
update-tag = Etiqueta
update-what-does-now = Qué hace ahora
update-subheading = Subtítulo
update-what-does = Qué hace
update-group = Grupo
update-project-name = Nombre del proyecto
update-one-line-summary = Resumen en una línea
update-text-2 = { $text } { $text2 }: { $steps ->
    [one] { $steps } paso
   *[other] { $steps } pasos
}{ $as_bool }
update-main-path = {" "}(ruta principal)
update-text-3 = { $count ->
    [one] { $count } enlace
   *[other] { $count } enlaces
}, { $count2 ->
    [one] { $count2 } bucle
   *[other] { $count2 } bucles
}, { $count3 ->
    [one] { $count3 } salida
   *[other] { $count3 } salidas
}; { $modules ->
    [one] { $modules } interfaz
   *[other] { $modules } interfaces
}
update-new-stage = Nueva sección { $text } «{ $text2 }»
update-stage-renumbered-as = Sección { $text } «{ $text2 }» renumerada como { $text3 }
update-order-steps-in-stage = Cambió el orden de los pasos de la sección { $text } «{ $text2 }»
update-stage-changed = Sección { $text } «{ $text2 }»: cambió { $k }
update-stage-removed = Sección { $text } «{ $text2 }» eliminada
update-new-step-in-stage = Nuevo paso «{ $text }» en la sección { $sid }, código { $key }
update-step-moved-from-stage = Paso «{ $text }» movido de la sección { $was_sid } «{ $stage_name }» a la sección { $sid } «{ $stage_name2 }»
update-step-code-locations-changed = Paso «{ $text }»: cambiaron las ubicaciones del código
update-step-interfaces-used-changed = Paso «{ $text }»: cambiaron las interfaces usadas
update-step-removed-was-in = Paso «{ $text }» eliminado (estaba en la sección { $sid })
update-new-interface = Nueva interfaz «{ $text }»
update-interface-how-s-recognized = Interfaz «{ $text }»: cambió cómo se reconoce o por dónde pasa
update-interface-removed = Interfaz «{ $text }» eliminada
update-links = Enlaces
update-loops = Bucles
update-exits = Salidas
update-lanes = Carriles
update-systems = Sistemas
update-start = Inicio
update-changed = Cambió { $label }
update-text-4 = { $more ->
    [one] { $more } más
   *[other] { $more } más
}
update-how-stages-steps-are = Cómo se disponen las secciones y los pasos
update-map-s-name-summary = El nombre y el resumen del mapa
update-stage-name-description = Sección { $text } «{ $text2 }»: nombre y descripción
update-step-name-description = Paso { $text } «{ $text2 }»: nombre y descripción
update-interface-name-description = Interfaz «{ $text }»: nombre y descripción
update-map-update-isn-t = La actualización del mapa no es un mapa
update-stage-no-longer-on = Esa sección ya no está en el mapa
update-stage-no-longer-in = Esa sección ya no está en la actualización del mapa
update-step-no-longer-in = Ese paso ya no está en la actualización del mapa
update-step-no-longer-on = Ese paso ya no está en el mapa
update-interface-no-longer-in = Esa interfaz ya no está en la actualización del mapa
update-interface-no-longer-on = Esa interfaz ya no está en el mapa
update-map-update-entry-isn = No se reconoce esta entrada de actualización del mapa

## Library: proposal
proposal-each-difference-needs-object = Cada diferencia necesita un objeto
proposal-difference-key-has-spaces = Una clave de diferencia tiene espacios al principio o al final
proposal-map-change-has-operation = El cambio de mapa { $key } tiene una operación o un contenido no reconocido
proposal-id-has-spaces-at = Un ID tiene espacios al principio o al final
proposal-in-use-or-retired = { $id } está en uso o retirado
proposal-isn-t-valid-stage = { $id } no es un ID de sección ni de paso válido
proposal-new-step-needs-code = Un paso nuevo necesita una ubicación de código
proposal-not-valid-module-id = ID de módulo no válido
proposal-code-location-must-be = La ubicación del código debe estar dentro de la raíz de fuentes
proposal-step-can-t-be = El paso { $id } no se puede retirar
proposal-handoff-refers-stage-doesn = handoff se refiere a una sección que no existe
proposal-remove-needs-true-or = remove necesita true o false
proposal-unknown-kind-flow = Tipo de flujo desconocido
proposal-several-differences-change-same = Varias diferencias cambian el mismo flujo { $slot }
proposal-difference-refers-doesn-t = La diferencia a la que se refiere no existe
proposal-retirement-destination-doesn-t = El destino del retiro no existe o está retirado
proposal-interface-module-refers-doesn = El módulo de interfaz al que se refiere no existe
proposal-flow-refers-something-doesn = El flujo se refiere a algo que no existe o está retirado
proposal-flow-remove-doesn-t = El flujo que se quiere quitar no existe
proposal-proposal-key-missing = Falta la clave de la propuesta
proposal-workspace-path-must-be = La ruta del espacio de trabajo debe estar en UTF-8
proposal-needs-approve-or-reject = Necesita approve o reject
proposal-map-changed-after-review = El mapa cambió después de la revisión; vuelve a comprobarlo
proposal-proposal-s-version-changed = La versión de la propuesta cambió o ya se gestionó
proposal-proposal-doesn-t-belong = La propuesta no pertenece al proyecto ni al espacio de trabajo revisados

## Library: module_edit
module-edit-file-not-found = No se encuentra el archivo { $file }
module-edit-outside-source-folder = Fuera de la carpeta de fuentes
module-edit-enter-full-symbol-name = Escribe el nombre completo del símbolo: { $raw }
module-edit-outside-worktree = Fuera del worktree
module-edit-repo-only-for-checking = --repo solo sirve para comprobar y mirar. Para añadir un módulo, elige con --map el mapa en el que escribir.
module-edit-module-added = Módulo { $trim } añadido
module-edit-module-id-must-start = Un ID de módulo debe empezar por una minúscula o un dígito y contener solo minúsculas, dígitos y guiones.
module-edit-map-already-has-id = El mapa ya tiene el ID { $id }; elige otro ID de módulo.
module-edit-module-id-retired-use = El ID de módulo { $id } está retirado; usa un ID nuevo.
module-edit-related-step-can-t = No se encuentra el paso relacionado { $step }; actualiza el mapa y vuelve a elegir.
module-edit-modules-needs-list = modules necesita una lista
module-edit-stages-missing = Falta stages
module-edit-nodes-missing = Falta nodes
module-edit-step-not-found = No se encuentra el paso
module-edit-code-needs-non-empty = code necesita un texto no vacío
module-edit-file-not-found-2 = No se encuentra el archivo { $f }
module-edit-choose-function = Elige una función
module-edit-outside-source-root = Fuera de la raíz de fuentes
module-edit-function-already-on-map = La función ya está en el mapa
module-edit-code-reference-missing = Falta la referencia al código
module-edit-function-can-t-be = Función: no se encuentra { $join } en { $file } ({ $projection })
module-edit-anchors-needs-list = anchors necesita una lista
module-edit-new-style-symbol-anchor = Un anclaje de símbolo de nuevo estilo necesita que se compruebe la fuente
module-edit-code-needs-list = code necesita una lista
module-edit-excluded-functions-needs-list = excluded_functions necesita una lista

## Library: worktree/external
worktree-external-map-was-changed-again = El mapa se volvió a cambiar después de la fusión
worktree-external-map-backup-from-before = No se puede comprobar la copia del mapa de antes de la fusión
worktree-external-map-backup-from-before-2 = No se puede leer la copia del mapa de antes de la fusión
worktree-external-original-map-s-binding = No se puede comprobar el vínculo del mapa original
worktree-external-map-backup-from-before-3 = La copia del mapa de antes de la fusión no coincide con el registro de asignación
worktree-external-external-map-can-t = No se puede bloquear el mapa externo
worktree-external-map-from-before-revert = No se puede apartar el mapa de antes de la reversión
worktree-external-restoring-map-backup-can = No se puede preparar la restauración de la copia del mapa
worktree-external-map-backup-can-t = No se puede restaurar la copia del mapa
worktree-external-restored-map-can-t = No se puede comprobar el mapa restaurado
worktree-external-restored-map-s-content = Hay que volver a comprobar el contenido del mapa restaurado
worktree-external-map-folder-missing = Falta la carpeta del mapa
worktree-external-external-map-changed-during = El mapa externo cambió durante la comparación
worktree-external-map-difference-output-missing = Falta la salida de diferencias del mapa
worktree-external-external-map-comparison-failed = Falló la comparación del mapa externo, o su contenido cambió
worktree-external-map-name-missing = Falta el nombre del mapa
worktree-external-external-map-s-binding = Cambió el vínculo del mapa externo
worktree-external-external-map-s-review = La hoja de revisión del mapa externo ha caducado; vuelve a revisarlo
worktree-external-external-map-s-content = El contenido del mapa externo no coincide con la confirmación
worktree-external-original-map-changed-before = El mapa original cambió antes de guardar

## Library: board
board-archmap-task-root-must = ARCHMAP_TASK_ROOT debe ser una ruta absoluta
board-task-folder-can-t = No se puede usar la carpeta de la tarea
board-task-folder-must-be = La carpeta de la tarea debe estar fuera del espacio de trabajo original
board-dispatch-lock-path-out = La ruta del bloqueo de asignación está fuera de los límites
board-another-dispatch-review-being = Se está confirmando otra revisión de asignación; vuelve a intentarlo: { $e }
board-waiting-for-phase-start = Esperando a que empiece la fase
board-run-state-recorded-current = Estado de ejecución registrado; el proceso actual no lo ha verificado
board-self-reported-activity-current = Actividad declarada por el agente; el proceso actual no la ha verificado
board-task-map-missing = Falta el mapa de la tarea
board-task-workspace-missing = Falta el espacio de trabajo de la tarea
board-task-folder-can-t-2 = No se puede leer la carpeta de la tarea: { $e }
board-task-folder-can-t-3 = No se puede acceder a la carpeta de la tarea: { $e }
board-task-entry-can-t = No se puede leer una entrada de tarea: { $e }
board-text = { $id }: { $e }
board-task-folder-s-link = El vínculo de la carpeta de la tarea está fuera de los límites
board-task-metadata-out-bounds = Los metadatos de la tarea están fuera de los límites
board-task-map-isn-t = El mapa de la tarea no está en el worktree registrado
board-task-round-file-out = El archivo de ronda de la tarea está fuera de los límites

## Library: context
context-bytes = { $label } { $bytes } bytes
context-what-would-be-sent = Lo que se enviaría ocupa { $total } bytes, más que el límite de { $LIMIT } bytes ({ $breakdown }). Elige menos pasos o archivos y vuelve a intentarlo.
context-attachment-looks-like-holds = El adjunto «{ $join }» parece contener un secreto; confírmalo antes de enviar.
context-text = », «
context-untitled = Sin título
context-selected-map-steps-are = Los pasos del mapa seleccionados ya no son válidos
context-text-2 = { $direction } de { $from } · { $id } { $title }
context-attachment = { $label } (adjunto { $index })
context-attachment-can-t-be = No se puede leer el adjunto «{ $label }»: { $error }

## Library: map_edit
map-edit-path-can-t-be = La ruta no se puede escribir en UTF-8
map-edit-user-data-folder-can = No se encuentra la carpeta de datos del usuario
map-edit-workspace-mismatch-task-bound = WORKSPACE_MISMATCH: la tarea solo está vinculada a su propio worktree
map-edit-workspace-mismatch-edit-commands = WORKSPACE_MISMATCH: los comandos de edición solo están vinculados al mapa de la tarea actual
map-edit-workspace-mismatch-only-task = WORKSPACE_MISMATCH: solo se puede escribir el mapa de la tarea
map-edit-needs-non-empty-text = { $label } necesita un texto no vacío
map-edit-needs-list-text = { $label } necesita una lista de textos
map-edit-map-needs-object = El mapa necesita un objeto
map-edit-history-needs-list = history necesita una lista
map-edit-question-already-has-another = La pregunta ya tiene otra respuesta
map-edit-map-was-switched-or = El mapa se cambió o se modificó; vuelve a abrirlo
map-edit-map-path-has-no = La ruta del mapa no tiene carpeta superior
map-edit-map-changed-while-editing = El mapa cambió durante la edición

## Library: proposal/approval
proposal-approval-task-map-missing = Falta el mapa de la tarea
proposal-approval-task-worktree-missing = Falta el worktree de la tarea
proposal-approval-approval-record-from-current = No se encuentra el registro de aprobación del espacio de trabajo actual
proposal-approval-proposal-has-newer-version = La propuesta tiene una versión más reciente o se retiró; vuelve a revisarla
proposal-approval-do-difference-doesn-t = La diferencia del pendiente no coincide con el elemento aprobado original
proposal-approval-do-target-doesn-t = El destino del pendiente no coincide con el alcance aprobado
proposal-approval-map-has-no-stages = El mapa no tiene secciones
proposal-approval-object-or-its-stage = El objeto o su sección no coinciden
proposal-approval-differs-from-what-was = { $field } difiere de lo aprobado
proposal-approval-approved-relation-missing = Falta la relación { $field } aprobada { $text }
proposal-approval-step-still-in-use = El paso aún está en uso, o el destino del retiro no coincide
proposal-approval-stage-handoff-doesn-t = El traspaso de la sección no coincide
proposal-approval-flow-differs-from-what = El flujo difiere de lo aprobado
proposal-approval-unknown-approval-operation = Operación de aprobación desconocida
proposal-approval-checked = Comprobado

## Library: anchors
anchors-source-check-didn-t = La comprobación de la fuente no encontró el archivo
anchors-settings-format-has-no = El formato de ajustes no tiene adaptador
anchors-setting-repeated-or-doesn = El ajuste está repetido o no existe
anchors-checked-file-location-or = Comprobada la ubicación del archivo o la clave de ajuste
anchors-not-enough-coverage-confirm = No hay cobertura suficiente para confirmar la definición
anchors-several-definitions-match = Coinciden varias definiciones
anchors-candidate-has-no-separate = El candidato no tiene evidencia propia de traslado o cambio de nombre
anchors-original-signature-gone-overload = La firma original ha desaparecido; hay que confirmar la identidad de la sobrecarga
anchors-language-or-fingerprint-version = El lenguaje o la versión de la huella no coinciden
anchors-fingerprint-baseline-used-missing = Falta la huella que usó la línea base
anchors-only-definition-was-found = Solo se encontró la definición; no está confirmado que la implementación coincida
anchors-checked-against-definition-available = Comprobado con la definición y las huellas disponibles
anchors-older-code-location-not = { $c } · una ubicación de código antigua, aún sin migrar
anchors-anchors-must-be-array = anchors debe ser un array
anchors-repeated-anchor-or-code = Un anclaje repetido, o code choca con la proyección de los anclajes

## Library: evidence
evidence-workspace-file-can-t = No se encuentra el archivo del espacio de trabajo
evidence-needs-non-empty-text = { $key } necesita un texto no vacío
evidence-junit-xml-isn-t = El XML de JUnit está mal formado: { $e }
evidence-needs-junit-testsuite-testsuites = Necesita un testsuite/testsuites de JUnit
evidence-testcase-name-needs-non = testcase.name necesita un texto no vacío
evidence-evidence-file-doesn-t = El archivo de evidencia no existe
evidence-interface-module-doesn-t = El módulo de interfaz no existe
evidence-not-valid-kind-evidence = Tipo de evidencia no válido
evidence-source-changed-while-reading = La fuente cambió mientras se leía la evidencia
evidence-map-changed-check-module = El mapa cambió; vuelve a comprobar el módulo.
evidence-question-isn-t-in = La pregunta no está en este espacio de trabajo
evidence-decision-record-can-t = No se encuentra el registro de decisión

## Library: worktree
worktree-dispatch-needs-clean-git = La asignación necesita un espacio de trabajo Git limpio; haz un commit o guarda los cambios con stash primero.
worktree-git-operation-in-progress = Hay una operación de Git en curso ({ $state }). Consulta git status antes de continuar.
worktree-needs-root-folder-git = Necesita la carpeta raíz de un espacio de trabajo Git
worktree-external-name-collision = El archivo modificado @external-map del repositorio coincide con el marcador del mapa externo. Mantén ese archivo sin cambios en esta tarea.
worktree-map-isn-t-committed = El mapa no está incluido en un commit de Git
worktree-task-folder-must-be = La carpeta de la tarea debe estar fuera del espacio de trabajo
worktree-git-path-too-long = Git para Windows no puede abrir el árbol de trabajo en esta ruta. Elige una ruta más corta para los datos de las tareas.
worktree-map-path-has-no = La ruta del mapa no tiene nombre de archivo
worktree-original-branch-changed-during = La rama original cambió durante la asignación; el worktree se conserva en { $folder }
worktree-git-snapshot-failed = Falló la instantánea de Git: { $from_utf8_lossy }
worktree-task-folder-path-isn = La ruta de la carpeta de la tarea no está en UTF-8
worktree-not-valid-git-object = ID de objeto de Git no válido

## Library: preview
preview-proposal-s-target-stage = La sección de destino de la propuesta no existe
preview-nodes-needs-list = nodes necesita una lista
preview-flow-needs-list = El flujo necesita una lista
preview-unknown-proposal-operation = Operación de propuesta desconocida
preview-task-map-path-missing = Falta la ruta del mapa de la tarea
preview-approved-proposal-version-can = No se encuentra la versión aprobada de la propuesta
preview-file-has-no-function = Este archivo no tiene ninguna definición de función que se pueda verificar
preview-static-call-graph-covers = El grafo de llamadas estático tiene límites; pueden faltar el despacho en tiempo de ejecución y las definiciones externas
preview-preview-includes-unknown-id = La vista previa incluye un ID desconocido

## Library: repo_group/git
repo-group-git-already-exists-choose-another = { $into } ya existe; elige otra carpeta.
repo-group-git-branch-name-isn-t = El nombre de la rama no es correcto.
repo-group-git-git-can-t-be = No se encuentra Git: { $e }
repo-group-git-cloning-didn-t-succeed = La clonación no salió bien: { $from_utf8_lossy }
repo-group-git-checking-for-updates-didn = La búsqueda de actualizaciones no salió bien: { $from_utf8_lossy }
repo-group-git-git-s-answer-can = No se puede leer la respuesta de Git: { $counts }
repo-group-git-you-have-uncommitted-changes = Tienes cambios sin commit; haz un commit antes de traer cambios.
repo-group-git-branch-has-no-remote = Esta rama no tiene rama remota, así que no hay de dónde traer cambios.
repo-group-git-both-sides-have-new = Ambos lados tienen commits nuevos; fusiónalos en Git. La fusión no es automática.

## Library: board/native
board-native-task-record-out-bounds = El registro de la tarea está fuera de los límites
board-native-original-map-path-missing = Falta la ruta del mapa original
board-native-worktree-path-missing = Falta la ruta del worktree
board-native-task-worktree-or-map = El worktree o el mapa de la tarea están fuera de los límites
board-native-not-valid-task-number = Número de tarea no válido
board-native-dispatch-number-or-role = El número de asignación o el registro de rol no es válido

## Library: overlay
overlay-outside-agent = Agente externo
overlay-works-in-workspace-as = Trabaja en este espacio de trabajo (según el agente)
overlay-active-in-workspace = Activo en este espacio de trabajo
overlay-has-open-question-waiting = Tiene una pregunta abierta, esperando confirmación

## Library: repo_group/system
repo-group-system-maybe = Quizá: { $kind } { $key }
repo-group-system-system-map = Mapa del sistema
repo-group-system-system-map-links-between = Mapa del sistema de { $parts_count ->
    [one] { $parts_count } repositorio
   *[other] { $parts_count } repositorios
}: { $join }. Los vínculos entre repositorios se deducen del código; los marcados con «Quizá» no son seguros.

## Library: agents/catalog
agents-catalog-model-list-too-large = La lista de modelos es demasiado grande
agents-catalog-looking-up-model-list = Falló la consulta de la lista de modelos { $status }
agents-catalog-claude-didn-t-answer = Claude no respondió a la solicitud de control del modelo
agents-catalog-model-list-isn-t = La lista de modelos no tiene el formato correcto
agents-catalog-client-returned-no-models = El cliente no devolvió ningún modelo para elegir

## Library: app_state
app-state-older-version-s-data = La carpeta de datos de la versión anterior debe ser una ruta absoluta
app-state-older-version-s-local = No se encuentra la carpeta de datos local de la versión anterior
app-state-older-project-preferences-need = Las preferencias antiguas del proyecto necesitan un objeto JSON
app-state-older-recent-projects-list = La lista antigua de proyectos recientes no es válida

## Library: lib
lib-workspace-mismatch-source-folder = WORKSPACE_MISMATCH: la carpeta de fuentes está fuera del worktree vinculado

## Library: agents/mod
agents-confinement-not-contained = El aislamiento de Codex no superó la comprobación en este equipo, así que no se inició nada ({ $mode }: { $seen }). Actualice Codex e inténtelo de nuevo. En Linux, compruebe también que el sistema permita a Codex usar su aislamiento bubblewrap.
agents-confinement-not-stopped = Coevon no pudo confirmar en este equipo que al detener también terminen los programas que quedan en segundo plano, así que no se inició nada. Actualice Codex e inténtelo de nuevo.
agents-mod-role-uses-read-only = Este rol usa acceso de solo lectura al worktree
agents-mod-external-task-map-must = Un mapa de tarea externo debe ser la copia del servicio en segundo plano en una carpeta de tarea propia

## Library: change_diff/batch
change-diff-batch-git-path-incomplete = La ruta de Git está incompleta
change-diff-batch-new-path-rename-missing = Falta la nueva ruta del cambio de nombre

## Library: anchors/confirm
anchors-confirm-chosen-anchor-couldn-t = No se pudo verificar el anclaje elegido

## Library: anchors/bind
anchors-bind-enter-full-symbol-name = Escribe el nombre completo del símbolo

## Library: redact
redact-credentials-hidden = [credenciales ocultas]

## Library: repo_group/file
repo-group-file-repository = Repositorio

## Library: repo_group/compare
repo-group-compare-step-no-longer-on = Este paso ya no está en el mapa.

## Library: change_diff
change-diff-parsing-was-cancelled = Se canceló el análisis

## Library: assembly/take
assembly-take-isn-t-on-map = { $id } no está en el mapa

## Library: assembly/plan
assembly-plan-new-project-s-map = El mapa del nuevo proyecto no tiene el formato correcto
assembly-plan-there-s-no-such = No existe esa sección
assembly-plan-only-ways-use-are = Solo se puede usar tal cual, adaptado o solo de referencia
assembly-plan-new-project-s-map-2 = El mapa del nuevo proyecto no tiene { $step }
assembly-plan-wasn-t-added-from = { $step } no se añadió desde otro repositorio

# Team collaboration
menu-team = Colaboración en equipo
nav-team = Equipo
nav-team-tip = Configurar equipo y ver ejecuciones
collab-config = Configuración
collab-runs = Ejecuciones
collab-template = Plantilla
collab-template-plan = Planificar + implementar + revisar
collab-template-lead = Responsable + dos ejecutores
collab-template-cross = Implementación + revisión cruzada
collab-template-solo = Individual
collab-apply = Aplicar plantilla
collab-replace = ¿Reemplazar equipo?
collab-replace-said = Esto sustituye el equipo y los cambios sin guardar.
collab-import = Importar equipo
collab-export = Exportar equipo
collab-save = Guardar equipo
collab-validate = Comprobar configuración
collab-add-member = Añadir miembro
collab-add-edge = Añadir relación
collab-member = Miembro
collab-name = Nombre
collab-role = Descripción del rol
collab-role-plan = Planificar y resumir
collab-role-implement = Implementar
collab-role-review = Revisar
collab-role-second = Implementar segunda tarea
collab-client = Agent
collab-model = Modelo
collab-effort = Esfuerzo de razonamiento
collab-default = Predeterminado
collab-permission = Permiso
collab-ro = Solo lectura
collab-ws = Puede editar
collab-read-only-reason = Claude y Antigravity son de solo lectura y solo ven los materiales que se les proporcionan; solo Codex puede editar archivos en una copia aislada.
collab-allow = Rutas permitidas (una por línea)
collab-deny = Rutas prohibidas (una por línea)
collab-maxseconds = Límite de tiempo (segundos)
collab-maxtokens = Límite de tokens (opcional)
collab-maxactions = Límite de acciones (opcional)
collab-entry = Entrada
collab-set-entry = Establecer como entrada
collab-delete-member = Quitar miembro
collab-map-scope = Usar alcance seleccionado del mapa
collab-relation = Tipo de relación
collab-from = Desde
collab-to = A
collab-assign = Asignar
collab-handoff = Traspasar
collab-review = Revisar
collab-rework = Rehacer
collab-reverse = Invertir
collab-delete-edge = Quitar relación
team-send = Enviar al equipo

# Team validation and runs
collab-issue-empty = Este campo no puede estar vacío.
collab-issue-scope = Un miembro con escritura necesita una ruta permitida no prohibida.
collab-issue-positive = El límite debe ser positivo.
collab-issue-path = Use rutas relativas al repositorio o comodines.
collab-issue-unreachable = Este miembro no es accesible desde la entrada; añada una relación.
collab-issue-member = Elija un miembro existente.
collab-issue-writer = La entrada debe alcanzar un miembro con escritura.
collab-issue-edge = Una relación no puede apuntarse a sí misma ni repetirse.
collab-issue-review = Este miembro requiere una relación de revisión.
collab-issue-invalid = Compruebe los campos marcados del equipo.
collab-file-error = No se pudo leer o escribir el archivo del equipo.
collab-no-runs = Aún no hay ejecuciones
collab-ready = Preparando
collab-running = En curso
collab-awaitingconfirmation = Esperando confirmación
collab-merging = Integrando
collab-merged = Integrado
collab-blocked = Bloqueado
collab-failed = Fallido
collab-stopped = Detenido
collab-stop = Detener
collab-merge = Integrar…
collab-merge-confirm = ¿Confirmar integración?
collab-merge-said = Los cambios propuestos solo se integrarán en tu rama tras confirmar.
collab-accepted = Cambios aceptados
collab-rejected = Cambios fuera de alcance rechazados
collab-directory-changed = Su directorio cambió durante la ejecución
collab-pair-limit = Límite de idas y vueltas alcanzado; tarea devuelta
collab-usage = Uso
collab-input-tokens = Tokens de entrada
collab-output-tokens = Tokens de salida
collab-unknown = Desconocido
collab-hidden = (oculto)
collab-summary = Cambios candidatos
collab-map-steps = Pasos del mapa afectados

# Team error messages
collab-team-client-unavailable = Este agente no está disponible: no está instalado, no ha iniciado sesión o no superó las comprobaciones.
collab-team-config-invalid = Configuración de equipo no válida
collab-team-disabled = La colaboración está desactivada
collab-team-busy = El equipo está ocupado con otra operación
collab-team-brief-empty = Seleccione tareas o escriba un encargo
collab-team-project-required = Abra un proyecto primero
collab-team-candidate-moved = El candidato cambió; revise de nuevo
collab-team-checkout-dirty = Hay cambios pendientes; integración rechazada
collab-team-confirmation-mismatch = La confirmación caducó; confirme de nuevo
collab-team-target-moved = La rama de destino cambió; integración rechazada
collab-team-not-awaiting-confirmation = Esta ejecución no espera confirmación
collab-team-action-limit = Límite de acciones alcanzado
collab-team-token-limit = Límite de tokens alcanzado
collab-team-member-timeout = Límite de tiempo del miembro alcanzado
collab-team-deadline = Límite de tiempo del equipo alcanzado
collab-team-handoff-limit = Límite de traspasos alcanzado
collab-team-pair-limit = Límite de idas y vueltas alcanzado
collab-team-stopped = Ejecución detenida
collab-team-agent-blocked = Miembro bloqueado
collab-team-agent-error = Error en la ejecución del miembro
collab-team-agent-failed = El miembro no completó la tarea
collab-team-handoff-invalid = Traspaso no válido
collab-team-route-invalid = El traspaso no sigue las relaciones del equipo
collab-team-review-required = Los cambios requieren revisión
collab-team-interrupted = Ejecución interrumpida
collab-team-git-error = Falló la operación del repositorio
collab-team-io-error = No se pudieron leer o escribir los datos
collab-team-store-error = Falló el almacenamiento del equipo
collab-team-isolation-unverified = No se pudo confirmar que la copia esté aislada; el trabajo no comenzó.
collab-team-round-changed = El directorio de la ronda cambió inesperadamente
collab-team-session-mismatch = El miembro no pudo retomar su trabajo anterior.
collab-team-state-invalid = El estado no permite esta acción
collab-team-redacted = Contenido oculto
collab-team-server = El servicio de equipo no completó la acción

# Team editing feedback
collab-run-label = Ejecución
collab-require-review = Revisión obligatoria al terminar
collab-saved = Equipo guardado

# Team timeline
collab-selected-run = Ejecución seleccionada
collab-seconds = Segundos
collab-actions = Acciones

# Team rounds
collab-round = Ronda

# Team file export
collab-save-before-export = Guarde el equipo antes de exportarlo.

# Template member names
collab-name-lead = Planificador
collab-name-implement = Implementador
collab-name-review = Revisor
collab-name-second = Segundo implementador

# Team returned work
collab-returned = El trabajo volvió a un miembro

collab-merge-accept = Confirmar integración

collab-project-storage = Los equipos se guardan por proyecto en los datos propios de la aplicación, no en el repositorio.

collab-issue-member-id = Hay un miembro duplicado o no reconocido; añádelo de nuevo.

collab-issue-version = Esta configuración procede de una versión no compatible.

collab-issue-worktree = El trabajo debe hacerse en una copia aislada.

collab-issue-confirmation = Una persona debe confirmar antes de integrar.

collab-issue-file = No se puede leer este archivo de configuración.

collab-issue-field = El contenido o formato de este campo no es correcto.

collab-send-title = ¿Enviar al equipo?

collab-send-confirm = Confirmar e iniciar

collab-send-members = Miembros del equipo para este trabajo

collab-send-brief = Vista previa del encargo

collab-send-branch = El equipo trabaja en una rama separada. Tu rama solo cambia cuando confirmas la integración.

collab-send-cost = Este trabajo consumirá tu cuota de agentes.

collab-send-changed = El proyecto o equipo cambió. Revísalo y confirma de nuevo.

collab-round-task = Tarea de esta ronda

collab-round-handoff = Quién recibió el trabajo y por qué

collab-round-result = Resultado de la ronda

collab-round-title = Ronda { $number } · { $name } ({ $agent })
collab-team-config-changed = El equipo cambió. Revísalo y confirma de nuevo.
collab-round-return-task = Resumir el trabajo y devolver el resultado
collab-discarded = Descartada
collab-discard = Descartar…
collab-discard-confirm = ¿Descartar esta ejecución?
collab-discard-details = Se eliminarán la rama de la tarea y las copias de trabajo de esta ejecución, incluidos sus cambios sin commit. Se conservarán el registro de ejecución, los eventos y los parches fuera de alcance.
collab-discard-accept = Descartar ejecución
collab-discard-dirty = Una copia de trabajo tenía cambios sin commit cuando se eliminó.

# 收尾一：审图修正（界面）
flow-module-link = { $how } { $module }
flow-verb-receive = recibe
flow-verb-read = lee
flow-verb-write = escribe
flow-verb-configure = configura
flow-verb-use = usa
flow-verb-interrupt = se activa por la interrupción de
section-summary = { $name }: { $summary }
section-collapse = contraer
section-expand = expandir
section-tip = { $summary } ({ $action })
section-tip-shortcut = { $summary } ({ $action }, Alt+{ $number })
decision-review-phase = Revisar esta fase
review-method-manual = Revisar a mano
legend-loop = Bucle
search-short = Buscar
selection-ask-button = Preguntar
unit-byte = B
unit-kb = kB
unit-mb = MB
neighbour-none = Ninguno
neighbour-no-previous = Sin paso anterior
neighbour-no-next = Sin paso siguiente
model-effort-phrase = esfuerzo { $name }
delivery-note-delivered = Entregada
delivery-note-pending = Aún sin entregar
review-evidence-passed = Aprobadas
review-evidence-returned = Devueltas
tests-none = Ninguna
acceptance-none = Ninguna
redline-passed = Aprobada
redline-expired = Sin actualizar
test-expired = Sin actualizar
phase-delivered-awaiting-review = Entregada, esperando revisión
redlines-all-passed = { $total ->
    [one] Aprobada
   *[other] Las { $total } aprobadas
}
redlines-count-passed = { $passed } de { $total } aprobadas
changed-files-outside = { $files }, con cambios fuera de alcance
role-name-frontend = Frontend
role-name-design = Diseño
pin-breakdown = Fijar el desglose técnico para que siga abierto al abrir otras pestañas
pane-toggle-name = Panel derecho: propiedades y chat
pane-toggle-tip = Panel derecho: propiedades y chat (Ctrl+I)
redline-failed = Fallida
redline-unverified = Sin verificar
decision-start-phase = Puedes iniciar esta fase

first-map-context-startup = inicialización
first-map-step-startup = Se invoca al iniciar mediante { $macro }
first-map-step-registered = Se registra mediante { $member } para que se pueda invocar desde fuera
first-map-step-assigned = Se asigna al campo { $field } en { $owner }
first-map-step-armed = Se configura mediante { $macro } en { $owner }
first-map-step-armed-top = Se configura mediante { $macro } en el ámbito del archivo
first-map-step-armed-by = Se configura mediante { $macro }
first-map-step-armed-unnamed = Se registra como función de retorno

first-map-step-handed-via = Recibe el control de { $owner } mediante { $via }
first-map-step-handed-argument = Se pasa como argumento a { $via } en { $owner }
first-map-step-handed-value = Se pasa como puntero a función en { $owner }
drill-hands-to = Transfiere el control a
drill-handed-from = Recibe el control de
first-map-step-exported = Se exporta mediante { $macro }. No se encontró quién la llama en el proyecto

drill-no-direct-caller = Sin llamadores directos
drill-no-direct-callee = Sin llamadas directas aquí
drill-handoff-via = mediante { $via }
drill-handoff-guess = Destino posible según el tipo
drill-handoff-lines = Las líneas discontinuas indican transferencias
drill-handoff-counts = Recibe el control de { $from ->
    [one] { $from } función
   *[other] { $from } funciones
} · cede el control a { $to ->
    [one] { $to } función
   *[other] { $to } funciones
}
drill-handoff-pointer = Puntero a función
drill-direct-lines = Las líneas continuas indican llamadas
drill-by-type = Por tipo
drill-type-lines = Las líneas de puntos indican posibles transferencias según el tipo
drill-unreviewed-links = Estas relaciones se deducen del código y nadie las ha revisado aún
drill-brief-function = Función

signals-title = Diagnóstico
signals-input = Pega una traza, URL, texto o clave de estado
signals-help = Deja el campo vacío para ver riesgos. Indica cuántos commits en vez de 7 días. Análisis local. Quita datos privados.
signals-week = 7 días
signals-window = Últimos 1 a 500 commits sin fusiones
signals-find = Buscar rutas
signals-focus = Ver selección
signals-clear = Quitar capa
signals-pin = Ver en el mapa
signals-noise = Marcos externos
signals-count = Archivos { $files } · Sitios { $nodes } · Externos omitidos { $noise }
signals-legend = Rojo indica la pila, verde cambios recientes o locales, amarillo posibles omisiones y morado riesgos. Las líneas discontinuas son indicios.
signals-nogit = Historial de Git no disponible.
signals-history = Commits revisados { $count }. Cambios masivos excluidos { $bulk }.
signals-limited = Cobertura parcial. Revisa el código.
signals-missing = Posible omisión · Cambio → Revisar
signals-empty = Sin resultados. Prueba una ruta relativa con línea o menos texto.
signals-state = Estado compartido · Escrituras y lecturas
signals-read = Lectura
signals-write = Escritura
signals-recent = Commits recientes del archivo
signals-emptycatch = Gestor de excepción vacío
signals-resource = Más adquisiciones que liberaciones. Revisa la propiedad.
signals-earlyexit = Una salida anticipada puede omitir la liberación de recursos
signals-untested = Sin referencia de prueba · Llamadores
signals-candidate = Coincidencia de nombre
signals-frame = Siguiente marco
signals-shared = Estado compartido
signals-emit = Emitir evento
signals-on = Escuchar evento
signals-publish = Publicar
signals-subscribe = Suscribirse
signals-api = Ruta de API
signals-request = Solicitud
signals-page = Página
signals-event = Evento
signals-topic = Tema
signals-env = Variable de entorno
signals-message = Mensaje entre procesos
signals-probe = Sonda aislada · Selecciona funciones abajo
signals-watch = Registrar entradas y salidas
signals-program = Ruta absoluta de Python o Node.js
signals-entry = Script relativo al repositorio
signals-consent = Usa scripts fiables en un repo limpio. Máximo 30 s en aislamiento. Los valores pueden ser privados. La copia se elimina al terminar.
signals-required = Elige de 1 a 16 funciones e indica ambas rutas.
signals-run = Confirmar y ejecutar aislado
signals-success = Éxito, copia eliminada · Muestras
signals-failed = Error, copia eliminada · Muestras
signals-missed = Sin retorno o excepción capturados

boundary-title = Pruebas de valores límite
boundary-select = Mantén Mayús y arrastra para seleccionar las funciones que quieres probar
boundary-help = Selecciona entre 1 y 16 funciones. Prueba negativos, cero, valores nulos válidos y límites del tipo sin escribir un script.
boundary-summary = Total · Correctas { $passed } · Fallidas { $failed } · Por revisar { $review } · Sin ejecutar { $blocked }
boundary-cleaned = Copias temporales eliminadas
boundary-generator-local = Generación local
boundary-generator-empty = El agente no añadió casos. Se usaron reglas locales.
boundary-generator-fallback = Agente no disponible o respuesta no válida. Se usaron reglas locales.
boundary-generator-agent = Casos o resultados esperados propuestos por el agente
boundary-input = Entrada
boundary-expected = Esperado
boundary-actual = Obtenido
boundary-failed = Fallida
boundary-passed = Correcta
boundary-review = Por revisar
boundary-blocked = Sin ejecutar
boundary-negative = Negativo
boundary-zero = Cero
boundary-null = Nulo
boundary-minimum = Mínimo
boundary-maximum = Máximo
boundary-cases = Otros casos
boundary-unsupported = Funciones de módulo de Python y Node.js, funciones sencillas de enteros de C/C++ y Rust y conversiones de IIO rescale. Se omiten firmas incompatibles, sobrecargas y nombres sensibles.
boundary-git = Analiza primero un proyecto Git con al menos un commit.
boundary-skipped = No hay funciones compatibles
boundary-compare = Probar también el commit anterior para comparar el comportamiento
boundary-agent = Pedir al agente casos y resultados esperados
boundary-provider = El modelo seleccionado recibirá código del proyecto y puede consumir créditos. Desmarca la opción para la generación local.
boundary-local = Sin modelo de chat seleccionado. Se usan reglas locales.
boundary-runtime = Intérpretes y compiladores · detectar o elegir
boundary-consent = Usa un repositorio de confianza sin cambios pendientes. Cada compilación o ejecución tiene un límite de 30 s. Los resultados pueden contener datos privados.
boundary-count = Selecciona entre 1 y 16 funciones.
boundary-running = Generando y ejecutando pruebas. La limpieza será automática…
boundary-run = Generar y ejecutar pruebas
boundary-basis-previous = Commit anterior
boundary-basis-agent = Resultado previsto por el agente, por verificar
boundary-basis-type = Tipo de retorno declarado
boundary-basis-test = Aserción existente
boundary-basis-unknown = Sin resultado esperado independiente. Solo se registra el resultado obtenido.
boundary-error-runtime = No se encontró el intérprete. Selecciónalo manualmente.
boundary-error-load = No se pudo cargar la función o el módulo. Comprueba las dependencias.
boundary-error-timeout = Tiempo de espera agotado
boundary-error-output = Resultado ausente o no válido
boundary-extra = Caso del agente
boundary-skip-count = Funciones omitidas { $count }
boundary-native = Clang para C/C++ y rustc para Rust. Se prueban signos, desbordamientos y divisiones por cero. Las conversiones IIO se ejecutan sin acceder al dispositivo.
boundary-tools = Selecciona python, node, clang, clang++ o rustc.
boundary-basis-checked = Prueba de límites. Verifica las restricciones de entrada.
boundary-basis-iio = Reglas de conversión IIO · cálculo entero independiente
boundary-guarded = Procesar la entrada sin excepciones no controladas ni errores aritméticos
boundary-positive = Positivo
boundary-minneg = Mínimo con −1
boundary-product = Máximo con 2
boundary-fixed = Escala de punto fijo
boundary-sign = Inversión de signo
boundary-divzero = División por cero
boundary-overflow = Desbordamiento de enteros
boundary-conversion = Retorno modular o conversión de enteros, por verificar
boundary-shift = Desplazamiento inválido
boundary-nullaccess = Desreferencia nula
boundary-panic = Excepción no controlada
boundary-error-clang = No se encontró Clang. Selecciona clang.
boundary-error-rustc = No se encontró el compilador Rust. Selecciona rustc.
boundary-error-compile = Error de compilación. Comprueba dependencias, cabeceras y versión del compilador.
boundary-error-link = Error de enlace. Comprueba el SDK de Windows, el entorno de C y el enlazador.
boundary-error-process = El proceso de prueba terminó de forma inesperada
boundary-signs = Combinaciones de signos
boundary-guard-count = { $count } fallos son pruebas de protección. Revisa las entradas permitidas.

## Command line on macOS and Linux
paths-not-absolute = { $name } debe ser una ruta absoluta (que empiece por /).
paths-no-home = No se encuentra tu carpeta personal. Define HOME, o define COEVON_HOME con la carpeta donde Coevon debe guardar sus archivos.
paths-cannot-create = No se puede crear la carpeta { $path }: { $error }
cbm-no-build = Coevon no tiene lector de código para esta plataforma ({ $platform }), así que aquí no puede leer el código. Plataformas compatibles: macOS (arm64, x86_64), Linux (x86_64, arm64) y Windows (x64).
cbm-missing = No se encuentra el lector de código (CBM { $platform } 0.9.0); debería estar en { $path }. Define COEVON_CBM con la ruta del lector, o vuelve a ejecutar el instalador: { $install }
cbm-not-executable = El lector de código { $path } (CBM { $platform } 0.9.0) no puede ejecutarse porque no tiene permiso de ejecución. Dale permiso con chmod +x, o vuelve a ejecutar el instalador: { $install }
cbm-unverified = { $path } no es el lector de código que fija Coevon (CBM { $platform } 0.9.0); por seguridad no se ejecutó. Si la variable COEVON_CBM o ARCHMAP_CBM está definida, quítala o haz que apunte al lector fijado; si no, vuelve a ejecutar el instalador: { $install }
open-no-browser = No se pudo abrir un navegador. Abre la página del mapa en un navegador: { $path }

## Shared page (the offline map build --html writes)
viewer-app-name = Mapa de arquitectura
viewer-title = { $project } — mapa de arquitectura
viewer-search-placeholder = Buscar pasos, interfaces, archivos o funciones
viewer-search-source-placeholder = Buscar nombres de archivo o rutas de carpeta
viewer-search = Buscar
viewer-keys = Atajos de teclado
viewer-pane-toggle = Mostrar u ocultar el panel de propiedades
viewer-pane = Panel de propiedades
viewer-views = Vistas
viewer-commands = Comandos
viewer-source = Carpetas de código
viewer-functions = Funciones
viewer-close = Cerrar
viewer-splitter = Cambiar el ancho del panel de propiedades
viewer-properties = Propiedades
viewer-pane-close = Cerrar el panel de propiedades
viewer-zoom-out = Alejar
viewer-zoom = Zoom
viewer-zoom-in = Acercar
viewer-canvas-label = Lienzo del mapa: arrastra para desplazarte, Ctrl+rueda para hacer zoom
viewer-copy-blocked = El navegador no permitió copiar. El texto completo está en la vista previa de la derecha; cópialo desde ahí.
viewer-nav-toggle = Expandir o contraer la navegación
viewer-flow-sub = { $counts }, en orden de ejecución
viewer-graph-sub = Todos los vínculos entre secciones, pasos e interfaces
viewer-no-modules-yet = Aún no se han importado interfaces
viewer-changes-sub-list = { $count ->
    [one] { $count } elemento en la lista de cambios
   *[other] { $count } elementos en la lista de cambios
}
viewer-changes-sub-history = { $count ->
    [one] { $count } cambio reciente
   *[other] { $count } cambios recientes
}
viewer-n-stages = { $count ->
    [one] { $count } sección
   *[other] { $count } secciones
}
viewer-n-steps = { $count ->
    [one] { $count } paso
   *[other] { $count } pasos
}
viewer-n-modules = { $count ->
    [one] { $count } interfaz
   *[other] { $count } interfaces
}
viewer-n-mods = { $count ->
    [one] { $count } módulo
   *[other] { $count } módulos
}
viewer-n-interfaces = { $count ->
    [one] { $count } interfaz
   *[other] { $count } interfaces
}
viewer-n-interfaces-short = { $count ->
    [one] { $count } interfaz
   *[other] { $count } interfaces
}
viewer-n-files = { $count ->
    [one] { $count } archivo
   *[other] { $count } archivos
}
viewer-n-dirs = { $count ->
    [one] { $count } carpeta
   *[other] { $count } carpetas
}
viewer-n-items = { $count ->
    [one] { $count } elemento
   *[other] { $count } elementos
}
viewer-n-functions = { $count ->
    [one] { $count } función
   *[other] { $count } funciones
}
viewer-functions-found = { $count ->
    [one] { $count } función
   *[other] { $count } funciones
}
viewer-n-hops = { $count ->
    [one] { $count } salto
   *[other] { $count } saltos
}
viewer-n-pins = { $count ->
    [one] { $count } pin
   *[other] { $count } pines
}
viewer-n-selected = { $count ->
    [one] { $count } elemento seleccionado
   *[other] { $count } elementos seleccionados
}
viewer-selected = Seleccionado: { $label } ({ $count ->
    [one] { $count } elemento
   *[other] { $count } elementos
})
viewer-nothing-selected = Nada seleccionado
viewer-not-tracing = Sin rastreo
viewer-downstream-n = Aguas abajo: { $count ->
    [one] { $count } lugar
   *[other] { $count } lugares
}
viewer-upstream-n = Aguas arriba: { $count ->
    [one] { $count } lugar
   *[other] { $count } lugares
}
viewer-code-version = Código { $version }
viewer-back-to-overview = Volver a la vista general del código
viewer-source-root = Raíz del código
viewer-open-flow = Abrir el flujo
viewer-downstream = Aguas abajo
viewer-downstream-tip = Rastrear aguas abajo: a qué afecta un cambio aquí
viewer-upstream = Aguas arriba
viewer-upstream-tip = Rastrear aguas arriba: de dónde vienen sus datos y condiciones
viewer-clear = Borrar
viewer-clear-tip = Borrar la selección, el rastreo y la búsqueda
viewer-hide-overview = Ocultar la vista general
viewer-show-overview = Mostrar la vista general
viewer-fit = Ajustar a la ventana
viewer-collapse-stages = Plegar por sección
viewer-interface-modules = Interfaces
viewer-all-edges = Todos los vínculos
viewer-all-edges-tip = Los vínculos entre pasos e interfaces suelen verse tenues
viewer-copy-all = Copiar todo ({ $count })
viewer-copy-all-tip = Copiar toda la lista de cambios para tu agente
viewer-clear-list = Vaciar la lista
viewer-add-to-list = Añadir a la lista
viewer-add-to-list-tip = Poner la selección y el cambio que escribiste en la lista de cambios
viewer-copy-order = Copiar orden de cambio
viewer-main-path = Ruta principal: { $path }
viewer-hands-over = , entrega { $what }
viewer-semi = ;{" "}
viewer-colon = :{" "}
viewer-paren = ({ $text })
viewer-jump-to = Ir a { $name }
viewer-main-path-overview = Vista general de la ruta principal
viewer-main-path-legend = Cada banda es una línea de ejecución; las flechas llevan lo que se entrega; las líneas rojas discontinuas son bucles
viewer-select-stage = Sección entera
viewer-select-stage-tip = Seleccionar todos los pasos de esta sección
viewer-open-stage-functions = Ver las funciones de esta sección
viewer-uses-modules = Interfaces que usa: { $names }
viewer-exit = Salida: { $exit }
viewer-side-and-base = Rutas laterales y base
viewer-group-other = Otros
viewer-no-steps = El mapa aún no tiene pasos.
viewer-graph-label = Mapa: { $counts }
viewer-stage-steps = { $steps }: { $titles }
viewer-name-kind = { $name } ({ $kind })
viewer-no-modules-title = Aún no hay interfaces
viewer-no-modules-how = Pide a tu agente que ejecute { $command } para importarlas desde CubeMX, un manifiesto de extensión o de plugin, package.json, etc., o escríbelas a mano a partir de lo que encuentra { $scan }.
viewer-import-target = carpeta del proyecto o archivo de configuración
viewer-irq = IRQ { $priorities }
viewer-used-in-steps = Usada en { $count ->
    [one] { $count } paso
   *[other] { $count } pasos
}
viewer-not-linked = No vinculada a ningún paso
viewer-pin-table = Todos los pines
viewer-col-pin = Pin
viewer-col-signal = Señal
viewer-col-label = Etiqueta
viewer-col-module = Módulo
viewer-col-mode = Modo
viewer-sort-hint = haz clic en un encabezado para ordenar
viewer-change-list = Lista de cambios
viewer-list-empty = La lista está vacía
viewer-list-empty-how = Elige un lugar en Flujo, Mapa o Interfaces, escribe cómo cambiarlo y elige «Añadir a la lista».
viewer-list-empty-how-2 = Cuando tengas varios, cópialos todos aquí para tu agente.
viewer-item-note = Nota del elemento { $n }
viewer-goals = Objetivos: { $goals }
viewer-move-up = Subir
viewer-move-down = Bajar
viewer-remove = Quitar
viewer-remove-tip = Quitar este elemento
viewer-copy-whole-list = Copiar toda la lista ({ $count ->
    [one] { $count } elemento
   *[other] { $count } elementos
})
viewer-recent-changes = Cambios recientes
viewer-history-empty = Cuando tu agente cambia el código, ejecuta coevon record; el registro aparece aquí y los pasos afectados se marcan como «cambiado» en el mapa.
viewer-recent-mark = cambiado
viewer-folder-path = Ruta de la carpeta actual
viewer-prev-page = Página anterior
viewer-next-page = Página siguiente
viewer-source-no-match = Ningún archivo ni carpeta coincide.
viewer-search-results = Resultados de búsqueda
viewer-root-files = Archivos en la raíz
viewer-browse-by-map = Explorar por grupos del mapa
viewer-file-distribution = Distribución de archivos
viewer-treemap-hint = El área indica el número de archivos, con subcarpetas · haz clic en un bloque para abrir su carpeta
viewer-files-here = Archivos aquí
viewer-treemap-label = Mapa de árbol de archivos por carpeta
viewer-open-submap = Abrir el mapa de un subsistema
viewer-file-path = Ruta del archivo
viewer-relative-path = Ruta relativa
viewer-copy-relative-path = Copiar la ruta relativa
viewer-copied-relative-path = Ruta relativa copiada
viewer-copy-path-blocked = El navegador no permitió copiar; selecciona la ruta del archivo y cópiala tú.
viewer-back-to-folder = Volver a su carpeta
viewer-up-one-level = Subir un nivel
viewer-top-folders = Carpetas de primer nivel
viewer-subfolders = Subcarpetas
viewer-files = Archivos
viewer-pick-something = Elige un paso o una interfaz
viewer-pick-how = Mayús selecciona una serie de pasos; Ctrl los añade de uno en uno.
viewer-pick-how-2 = Clic derecho para rastrear, copiar o añadir a la lista.
viewer-interface-module = Interfaz
viewer-remove-id = Quitar { $id }
viewer-remove-from-selection = Quitar de la selección
viewer-prop-code = Código
viewer-prop-state = Estado
viewer-prop-timing = Temporización
viewer-prop-settings = Ajustes
viewer-prop-records = Registros
viewer-auto-found = Encontrada automáticamente: { $at }
viewer-written-in-map = Escrito en el mapa
viewer-prop-config = Configuración
viewer-prop-irq = Interrupciones
viewer-irq-priority = prioridad { $priority }
viewer-irq-sub = subprioridad { $sub }
viewer-prop-via = A través de
viewer-prop-used-by = Usada por
viewer-prop-match = Nombres con que se la reconoce
viewer-prev-step = Paso anterior
viewer-before-this = Antes de esta parte
viewer-next-step = Paso siguiente
viewer-after-this = Después de esta parte
viewer-reach = Alcance
viewer-reach-sub = rastreado por los datos y el flujo de control
viewer-how-to-change = Cómo cambiarlo
viewer-goals-label = Objetivos
viewer-note-placeholder = Qué falla ahora y en qué debe convertirse (puedes dejarlo vacío y completarlo tras copiar)
viewer-change-order = Orden de cambio
viewer-goals-pick = Objetivos (puedes elegir varios)
viewer-note = Nota
viewer-copy-order-tip = Copiar para tu agente
viewer-add-to-list-later = Reúne varios y entrégalos juntos
viewer-preview = Vista previa
viewer-copied-order = Orden de cambio copiada; pégala a tu agente.
viewer-added-to-list = Añadido a la lista de cambios ({ $count ->
    [one] { $count } elemento
   *[other] { $count } elementos
}). Cópialos todos desde Cambios.
viewer-copied-list = Lista de cambios copiada entera ({ $count ->
    [one] { $count } elemento
   *[other] { $count } elementos
}).
viewer-open-functions = Ver sus funciones
viewer-trace-down = Rastrear aguas abajo
viewer-trace-up = Rastrear aguas arriba
viewer-add-to-change-list = Añadir a la lista de cambios
viewer-copy-ids = Copiar los identificadores
viewer-copied = Copiado: { $text }
viewer-copy-code-locations = Copiar las ubicaciones de código
viewer-copied-code-locations = Ubicaciones de código copiadas
viewer-copy-code-location = Copiar la ubicación del código
viewer-copy-x = Copiar { $text }
viewer-show-in-flow = Mostrar en Flujo
viewer-show-in-modules = Mostrar en Interfaces
viewer-show-in-graph = Mostrar en el Mapa
viewer-select-whole-stage = Seleccionar toda la sección
viewer-key-esc = Borrar búsqueda, rastreo y selección; cerrar menús
viewer-key-move = Moverse entre pasos
viewer-key-range-keys = Mayús+flechas / Mayús+clic
viewer-key-range = Seleccionar una serie de pasos
viewer-key-add-keys = Ctrl+clic / Ctrl+Espacio
viewer-key-add = Añadir de uno en uno
viewer-key-trace = Rastrear aguas abajo / aguas arriba
viewer-copy-whole-change-list = Copiar toda la lista de cambios
viewer-key-f6 = Moverse entre navegación, contenido y panel de propiedades
viewer-key-menu-keys = Mayús+F10 / tecla Menú
viewer-key-menu = Menú contextual
viewer-key-pan-keys = Mapa: arrastrar / rueda
viewer-key-pan = Desplazar
viewer-key-zoom-keys = Mapa: Ctrl+rueda, + / -, 0
viewer-key-zoom = Zoom, ajustar a la ventana
viewer-key-drill-in-keys = Doble clic en un paso
viewer-key-drill-in = Ver las funciones del paso
viewer-key-drill-up = Subir un nivel en la vista de funciones
viewer-drill-inferred = deducido del código
viewer-drill-near = muchas funciones: esta página solo incluye las del mapa y sus llamadores y llamadas más cercanos
viewer-drill-path = Dónde estás en la vista de funciones
viewer-crumb-map = Mapa
viewer-back = Subir un nivel
viewer-copy-location = Copiar la ubicación
viewer-called-from-n = { $count ->
    [one] Llamada desde { $count } lugar
   *[other] Llamada desde { $count } lugares
}
viewer-calls-n = { $count ->
    [one] llama a { $count } función
   *[other] llama a { $count } funciones
}
viewer-shared-helpers = { $count ->
    [one] { $count } función auxiliar compartida
   *[other] { $count } funciones auxiliares compartidas
}: se llaman desde muchos sitios, así que se pliegan
viewer-show-more = Mostrar { $count } más
viewer-not-in-page = { $count ->
    [one] { $count } más no está en esta página
   *[other] { $count } más no están en esta página
}
viewer-more-not-drawn = { $count } más sin dibujar.
viewer-stage-more = Esta sección tiene { $count ->
    [one] { $count } función más sin dibujar
   *[other] { $count } funciones más sin dibujar
}; entra en uno de sus pasos para ver todas sus funciones.
viewer-step-no-functions = Este paso no tiene ubicación de código hasta el nivel de función.
viewer-whole-file = Archivo completo
viewer-whole-file-n = Archivo completo · { $count ->
    [one] { $count } función
   *[other] { $count } funciones
}
viewer-file-more = Este archivo tiene { $count ->
    [one] { $count } función más sin dibujar
   *[other] { $count } funciones más sin dibujar
}; puedes llegar a ellas desde las funciones que las llaman.
viewer-function-gone = Esta página no tiene ese lugar; puede que el código haya cambiado.
viewer-belongs-to = Sus pasos
viewer-copy-fn-order-tip = Copiar una orden de cambio para esta función, para pegarla a tu agente
viewer-lines-note = Las líneas son llamadas deducidas del código; nadie las ha revisado.
viewer-open-step-functions = Ver las funciones de este paso
viewer-first-n = se muestran las { $count } primeras
viewer-drill-landing = Elige una sección o un paso para ver sus funciones
viewer-drill-landing-hint = También puedes hacer doble clic en un paso de Flujo o escribir el nombre de una función en la búsqueda.

## Command line: MCP in any project, connecting agents
mcp-open-a-project = Coevon no tiene ningún proyecto que mirar: { $folder } es tu carpeta personal o la raíz de una unidad, y Coevon no la dibuja. Abre tu agente en la carpeta de un proyecto, o añade --repo y la carpeta del proyecto a coevon mcp en su configuración MCP.
mcp-folder-missing = No se encuentra la carpeta del proyecto: { $folder }
mcp-task-elsewhere = Este agente está trabajando en una tarea y solo puede consultar el worktree de esa tarea, pero --repo indica { $folder }.
mcp-draft-note = Este mapa se acaba de dibujar a partir del código. No está guardado y en esta sesión solo se puede consultar. Ejecuta coevon map en el proyecto para guardarlo y abrirlo en el navegador.
mcp-draft-tools = (Este proyecto aún no tiene mapa: la primera llamada dibuja uno a partir del código, lo que tarda de unos segundos a un minuto; esta sesión solo puede consultarlo.)
mcp-draft-read-only = Este proyecto no tiene un mapa guardado, así que esta sesión solo puede consultar: sin registros, preguntas ni propuestas. Ejecuta coevon map en el proyecto para guardar el mapa y vuelve a conectar Coevon.
mcp-draft-no-place = No hay dónde guardar el mapa dibujado a partir del código: { $problem }
mcp-config-scope-unsupported = Por ahora solo se admite --scope user (tu propia configuración de usuario), no { $scope }.
mcp-config-no-program = Coevon no sabe dónde está su propio programa, así que no puede escribirlo en la configuración.
mcp-config-not-utf8 = La ruta del programa coevon, { $path }, tiene caracteres que los archivos de configuración no admiten.
mcp-config-plan-set = Coevon se conectará a estos agentes:
mcp-config-plan-remove = Coevon se quitará de estos agentes:
mcp-config-missing = No está en este equipo; se omite
mcp-config-same = Ya está conectado; no hay nada que cambiar
mcp-config-nothing-to-remove = No hay entrada coevon; nada que quitar
mcp-config-file = Archivo: { $path }
mcp-config-runs = Ejecuta: { $command }
mcp-config-manual = Coevon no puede ejecutar sus comandos por ti. Ejecútalos en una terminal:
mcp-config-now = Ahora: { $entry }
mcp-config-now-none = Ahora: sin entrada coevon
mcp-config-now-unknown = Ahora: no se puede leer su configuración
mcp-config-becomes = Pasa a ser: { $entry }
mcp-config-becomes-none = Pasa a ser: sin entrada coevon
mcp-config-codex-no-folder = La carpeta de configuración de Codex { $path } aún no existe. Abre Codex una vez y vuelve a ejecutar coevon mcp-config.
mcp-config-not-json = { $path } no es JSON estricto (quizá tiene comentarios), así que Coevon lo deja como está. Añade tú la entrada coevon a mcpServers.
mcp-config-not-object = { $path } no parece la configuración de Cursor (el nivel superior y mcpServers deben ser objetos JSON), así que Coevon lo deja como está.
mcp-config-not-toml = { $path } no es TOML que Coevon pueda leer (o su mcp_servers no es una tabla), así que Coevon lo deja como está. Corrígelo primero o añade tú la sección coevon.
mcp-config-cannot-read = No se puede leer { $path }: { $problem }
mcp-config-cannot-write = No se pudo escribir { $path }: { $problem }
mcp-config-not-text = no es un archivo de texto
mcp-config-broken-link = { $path } es un enlace a un archivo que no existe, así que Coevon lo deja como está.
mcp-config-ask = ¿Aplicar estos cambios? [Y/n]
mcp-config-nothing-changed = No se ha cambiado nada.
mcp-config-not-terminal = Aquí no hay una terminal para confirmar, así que no se ha cambiado nada. Para aplicar los cambios, vuelve a ejecutarlo con --yes, o añade tú la configuración de arriba.
mcp-config-done = { $client }: conectado.
mcp-config-done-same = { $client }: ya estaba conectado; no se ha cambiado nada.
mcp-config-removed = { $client }: coevon quitado.
mcp-config-removed-none = { $client }: no hay entrada coevon; nada que quitar.
mcp-config-skipped = { $client }: no está en este equipo; se omite.
mcp-config-do-yourself = { $client }: Coevon no puede ejecutar sus comandos por ti. Ejecútalos en una terminal:
mcp-config-left = { $client }: { $why }
mcp-config-claude-failed = Claude Code no aceptó la configuración: { $problem }
mcp-config-backup = El archivo anterior está guardado en { $path }
mcp-config-restart = Reinicia estos agentes (o abre una sesión nueva) para usar Coevon en cualquier proyecto.
mcp-config-none-found = No se encontraron Claude Code, Codex ni Cursor en este equipo. Ejecuta coevon mcp-config --print y añade tú lo que muestre.
mcp-config-some-failed = No se pudo cambiar la configuración de algunos agentes; consulta lo anterior.
mcp-config-legacy-hint = Arriba está la configuración MCP del mapa de este proyecto. Para conectar Claude Code, Codex y Cursor a Coevon, ejecuta: coevon mcp-config --client all

## Command line: pages that go down to functions
build-drill-unavailable = No se pudieron leer las funciones y llamadas, así que esta página no baja más allá de los pasos. { $problem }
build-drill-included = La página incluye { $count ->
    [one] { $count } función
   *[other] { $count } funciones
} y las llamadas entre ellas: puedes bajar de un paso a cualquier función.

## Línea de comandos: de una carpeta a su mapa con un solo comando (coevon map)
oneshot-unknown-language = No existe el idioma de interfaz «{ $lang }». Elige uno de estos: zh-CN, en, fr, es, ru, ar.
oneshot-not-a-folder = No existe la carpeta { $path }. Para hacer el mapa de una carpeta, indícala: coevon map ruta/al/proyecto. Para los demás comandos, consulta coevon --help.
oneshot-too-broad = { $path } es tu carpeta personal, una carpeta por encima de ella o la raíz de un disco, así que contiene mucho más que un proyecto. Haz el mapa de la carpeta de un proyecto, por ejemplo: coevon map ruta/al/proyecto. Para hacerlo de todos modos, añade --full.
oneshot-out-not-folder = { $path } es un archivo; --out necesita una carpeta.
oneshot-no-place = Coevon no sabe dónde guardar el mapa. { $problem }Indica una carpeta con --out <carpeta>.
oneshot-place-in-repo = La carpeta del mapa, { $path }, se solapa con este repositorio, y Coevon nunca escribe en un repositorio. Define COEVON_MAPS con una carpeta fuera de él, o indica una con --out <carpeta>.
oneshot-out-in-repo = { $path } está dentro de este repositorio, y Coevon nunca escribe en un repositorio. Indica con --out una carpeta fuera de él, u omite --out para usar la carpeta donde Coevon guarda los mapas.
oneshot-kept-unreadable = No se puede leer el mapa guardado para esta carpeta, { $path }. Añade --refresh para dibujar uno nuevo; el archivo anterior se queda al lado.
oneshot-map-unreadable = No se puede leer el mapa { $path }: { $problem }
oneshot-map-code-elsewhere = Según el mapa, su código está en { $root }, que no está en { $folder }, así que la página muestra el mapa tal cual, sin leer ni comprobar el código.
oneshot-using-repo-map = Se usa el mapa propio del repositorio, docs/arch-map.json
oneshot-repo-map-not-redrawn = El mapa propio de un repositorio nunca se vuelve a dibujar, así que --refresh no se le aplica; se usó tal como está.
oneshot-using-kept-map = Se usa el mapa guardado para esta carpeta: puede tener cambios de una persona o de un agente. Para volver a dibujarlo a partir del código, añade --refresh (el mapa actual se queda al lado).
oneshot-kept-backup = El mapa anterior se guardó como { $path }.
oneshot-large = Este repositorio es demasiado grande para leer todo su código de una vez, así que el mapa es una vista general de las carpetas. Para ver una parte en detalle, haz el mapa de una subcarpeta, por ejemplo: coevon map { $example }. Para leerlo todo, añade --full.
oneshot-large-no-drill = Este repositorio es demasiado grande para leer todas sus funciones de una vez, así que la página no baja más allá de los pasos. Añade --full para incluirlas.
oneshot-no-reader = No se puede usar el lector de código, así que el mapa es una vista general de las carpetas, sin funciones. { $problem }
oneshot-no-code = Nada de aquí pudo ir al mapa como funciones (puede que todo sean pruebas, ejemplos o un lenguaje que el lector de código no conoce), así que el mapa es una vista general de las carpetas.
oneshot-problems = El mapa y el código no coinciden en { $count ->
    [one] { $count } sitio
   *[other] { $count } sitios
}; la página muestra el mapa tal como está:
oneshot-problems-more = …y { $count } más
oneshot-stage-counting = Contando los archivos
oneshot-stage-page = Creando la página
oneshot-done = { $project }: { $stages ->
    [one] { $stages } sección
   *[other] { $stages } secciones
}, { $steps ->
    [one] { $steps } paso
   *[other] { $steps } pasos
}, { $files ->
    [one] { $files } archivo
   *[other] { $files } archivos
}, { $seconds } s. Página: { $path }
oneshot-done-overview = Vista general de las carpetas de { $project }: { $stages ->
    [one] { $stages } sección
   *[other] { $stages } secciones
}, { $steps ->
    [one] { $steps } paso
   *[other] { $steps } pasos
}, { $files ->
    [one] { $files } archivo
   *[other] { $files } archivos
}, { $seconds } s. Página: { $path }
oneshot-page-drawing = Dibujando el mapa de { $project }…
oneshot-page-drawing-note = Esta página se convierte en el mapa en cuanto esté listo.
oneshot-page-stopped = Se detuvo el dibujo del mapa de { $project }
oneshot-page-stopped-note = Vuelve a ejecutar coevon map para dibujarlo.
oneshot-page-failed = No se pudo dibujar el mapa de { $project }

## coevon trace, coevon report
trace-need = Indique qué falló, entre comillas: coevon trace "el mensaje de error o la URL". Para una traza o un registro, páselo por la entrada estándar, por ejemplo: coevon trace - < error.log
trace-brief-title = Problema en { $project }:
trace-brief-ask = Lea primero estos lugares en vez de buscar en todo el proyecto. Provienen de un análisis estático, así que confirme la causa en el código antes de cambiar nada. Después haga la corrección más pequeña posible y diga qué cambió y cómo comprobarlo.
viewer-found = Localizar
viewer-found-sub = Del problema al código que hay detrás
viewer-found-start = Mire aquí primero
viewer-found-next = Código relacionado
viewer-found-links = Cómo se conecta
viewer-found-none = Nada en el código coincide con esto.
viewer-found-none-how = Pruebe con el texto exacto del error, una ruta de URL o las líneas de la traza que nombran sus archivos.
viewer-found-mount = Coincide al omitir { $prefix }, que parece ser el prefijo de la aplicación.
viewer-found-template = Coincide con un mensaje cuyas partes variables se rellenan al ejecutarse.
viewer-found-limited = No se revisaron todos los archivos y enlaces. Puede haber más.
viewer-found-static = Encontrado leyendo el código. No se ejecutó nada, así que confirme la causa antes de cambiar algo.
viewer-found-step = En el mapa: { $step }
viewer-found-near = Mismo archivo que { $step }
viewer-found-recent = { $count ->
    [one] { $count } commit reciente
    [many] { $count } commits recientes
   *[other] { $count } commits recientes
}
viewer-found-uncommitted = Cambiado, sin confirmar
viewer-found-together = { $changed } cambió. { $missing } suele cambiar con él, pero esta vez no.
viewer-found-calls = Llama a
viewer-found-copy = Copiar para una herramienta de IA
viewer-found-copied = Copiado. Péguelo en su herramienta de IA.
viewer-found-show = Ver en el mapa
report-title = Informe de cambios de { $project }, comparado con { $base }
report-nothing = No ha cambiado nada desde { $base }. Para commits ya hechos, indique uno anterior, por ejemplo: coevon report --since HEAD~1
report-no-git = El informe de cambios necesita un repositorio Git: así sabe Coevon qué cambió.
report-no-first-commit = Este proyecto aún no tiene ningún commit, así que no hay con qué comparar. Haga un primer commit y los cambios posteriores se podrán describir.
report-no-commit = Aquí no existe el commit { $commit }.
report-allow-outside = { $path } no está dentro del proyecto. Dé a --allow una ruta desde la carpeta del proyecto.
report-testing = Ejecutando su prueba: { $command }
report-test-not-started = No se pudo iniciar la prueba. { $problem }
viewer-report = Informe de cambios
viewer-report-sub = Qué cambió, a qué puede afectar y qué se comprobó
viewer-report-ok = Solo cambiaron archivos permitidos y su prueba pasó.
viewer-report-look = Compruébelo antes de aceptarlo. Abajo quedan preguntas abiertas.
viewer-report-stop = No lo acepte todavía. Vea lo que está marcado abajo.
viewer-report-what = Qué cambió
viewer-report-file-changed = Cambiado
viewer-report-file-new = Nuevo
viewer-report-file-deleted = Eliminado
viewer-report-affects = A qué puede afectar
viewer-report-uses = usa { $name }
viewer-report-affects-none = No se encontró otra función que llame a lo que cambió. Pueden faltar llamadas decididas al ejecutarse.
viewer-report-unread = No se pudieron leer las funciones, así que se desconoce a qué afecta.
viewer-report-scope = ¿Respetó los archivos permitidos?
viewer-report-scope-in = { $count ->
    [one] Sí. El archivo cambiado está permitido.
    [many] Sí. Los { $count } archivos cambiados están permitidos.
   *[other] Sí. Los { $count } archivos cambiados están permitidos.
}
viewer-report-scope-out = { $count ->
    [one] No. Cambió { $count } archivo fuera del límite:
    [many] No. Cambiaron { $count } archivos fuera del límite:
   *[other] No. Cambiaron { $count } archivos fuera del límite:
}
viewer-report-scope-none = No se fijó ningún límite, así que no se puede juzgar. Añada --allow con un archivo o carpeta.
viewer-report-scope-stale = El límite guardado ya no coincide con el mapa, así que no se puede juzgar. Elija de nuevo las funciones permitidas.
viewer-report-split-index = La versión preparada de estos archivos difiere de la copia de trabajo. Las pruebas usan la copia de trabajo. Revise los cambios preparados antes de confirmar.
viewer-report-test = ¿Pasó la prueba?
viewer-report-test-none = No se ejecutó ninguna prueba, así que nada demuestra que funcione. Añada --test "su comando de prueba".
viewer-report-test-ok = Pasó: { $command } ({ $seconds } s)
viewer-report-test-bad = Falló: { $command } (código de salida { $code })
viewer-report-try = Pruébelo usted
viewer-report-try-routes = Estas direcciones ejecutan código que cambió. Abra la página que las usa y repita la acción una vez:
viewer-report-try-none = Abra la aplicación y repita una vez lo que pidió. Luego actualice y compruebe que se mantiene.
viewer-report-static = Elaborado a partir de Git y del código, sin un modelo de IA. No juzga si el cambio hace lo que usted quería.
viewer-report-copy = Copiar el informe
viewer-report-copied = Informe copiado.
viewer-report-scope-setup = La configuración de Coevon añade instrucciones, hooks y un mapa. Si acaba de hacerla, confirme esos archivos en un commit y no volverán a aparecer.
guard-blocked = Bloqueado. Esta edición no está permitida.
guard-locked = Archivo bloqueado: { $file }
guard-allowed = Solo se permite: { $scope }
guard-protected = Los archivos de reglas y el mapa no se pueden desbloquear
guard-unreadable = No se pudo leer la lista de archivos permitidos
guard-changed = El mapa o el proyecto ha cambiado. Elija de nuevo qué se puede editar.
guard-patch = No se pudieron comprobar todas las rutas del parche
guard-only-edit = Solo se pueden editar los archivos elegidos. No se permite crear, eliminar ni mover archivos.
guard-event = No se pudieron comprobar la herramienta y el archivo
guard-outside = La ruta está fuera de este espacio de trabajo
guard-none = Aún no se ha elegido qué se puede editar
commit-blocked = { $count ->
    [one] Se detuvo este commit. { $count } archivo está fuera del límite:
   *[other] Se detuvo este commit. { $count } archivos están fuera del límite:
}
commit-how = Pida a la herramienta de IA que restaure estos archivos, o elija usted de nuevo qué puede cambiar: coevon init --agents --allow
commit-no-map = El mapa de Coevon ya no está, así que este commit no se comprobó.
finish-title = Informe de Coevon: { $verdict }
finish-files = { $count ->
    [one] Se cambió { $count } archivo.
   *[other] Se cambiaron { $count } archivos.
}
finish-test = Su prueba: { $result }
finish-no-test = No se ejecutó ninguna prueba.
finish-during-test = Estos archivos cambiaron durante la prueba. Los cambios que sigan presentes se revisarán en la próxima parada.
finish-page = Informe completo: { $path }
finish-failed = Coevon no pudo escribir el informe: { $problem }
finish-too-long = tardó demasiado en este proyecto. Ejecute coevon report usted mismo.
guide-agent-commit-taken = Este proyecto ya tiene su propia comprobación de commits ({ $path }). Coevon no la ha tocado. Para añadir esta, ponga en ella la línea siguiente y ejecute de nuevo la orden sin --commits:
    { $line }
finish-in = Todos están permitidos.
finish-out = { $count ->
    [one] { $count } archivo está fuera del límite:
   *[other] { $count } archivos están fuera del límite:
}
viewer-blocked-connected = Bloqueado, pero conectado con los archivos permitidos: el límite puede ser demasiado estrecho
viewer-blocked-other = Bloqueado, sin conexión directa con los archivos permitidos: la herramienta pudo desviarse
viewer-blocked-edit = Editar
viewer-blocked-create = Crear
viewer-blocked-delete = Eliminar
viewer-blocked-move = Mover
viewer-blocked-times = Intentos: { $count }
viewer-blocked-via = Conectado a través de { $name }
viewer-blocked-note = La protección registra qué archivo quiso cambiar la herramienta. La herramienta no dice por qué. Las conexiones salen del código y del mapa: revisa el archivo antes de permitirlo.
viewer-report-no-change = No se cambió ningún archivo.
blocked-title = Ediciones bloqueadas
blocked-files = Archivos: { $count }. Conectados con los permitidos: { $connected }
blocked-allow = Permitir este archivo
blocked-allow-tip = Añade solo este archivo, desde la próxima edición de la herramienta. Sigue permitido hasta que vuelvas a elegir las funciones editables.
blocked-allowed = Ya se puede editar { $file }.
viewer-widened-title = Archivos permitidos expresamente
blocked-reason-placeholder = Motivo del permiso (opcional, aparece en los informes)
blocked-reason-invalid = Escribe una sola línea de hasta 240 caracteres u omite el motivo.
blocked-source-cli = Línea de comandos
blocked-source-desktop = Aplicación de escritorio
blocked-actor = Cuenta local { $name }
blocked-prior-edits = Ediciones bloqueadas antes del permiso: { $count } ({ $tools })
blocked-reason = Motivo: { $reason }
finish-widened = Archivos permitidos expresamente: { $count }
blocked-audit-damaged = Faltan registros de permisos o están dañados. Se han suspendido los nuevos permisos. Guarda una copia de widened.jsonl y vuelve a elegir las funciones editables.
blocked-audit-missing = Archivos del límite actual sin registro de permiso correspondiente: { $count }.
blocked-audit-legacy = Registro antiguo, posiblemente de un límite anterior
blocked-offer-changed = Han cambiado el límite, el archivo o las ediciones bloqueadas. Revisa la lista actual antes de volver a intentarlo.
blocked-read-failed = No se pudieron leer los registros locales. Comprueba el límite guardado y vuelve a abrir la página de cambios.
guide-commit-in-use = El gancho de commit se modificó o pertenece a otro árbol de trabajo o mapa. Coevon lo ha conservado. Revisa { $path } antes de activar la comprobación.
finish-state-unreadable = El estado del informe no se puede leer o es demasiado grande. Se omitió la prueba automática. Revisa finish-state.json o vuelve a configurar los informes.
finish-config-unreadable = No se pudo leer finish.json. No se ejecutó ninguna prueba automática. Revisa la configuración del informe e inténtalo de nuevo.
viewer-blocked-unavailable = Edición no disponible. Comprueba si falta el archivo, es un enlace o está en otra ruta.
blocked-log-damaged = Hay registros de bloqueo dañados. Los permisos nuevos están en pausa. Guarda una copia de blocked.jsonl, borra los bloqueos y vuelve a intentar la edición.
map-project-docs-unsafe = No se puede crear el mapa aquí. Comprueba que docs sea una carpeta normal y que el destino no se haya redirigido.
blocked-clear = Borrar registros
blocked-clear-tip = Olvida estas ediciones bloqueadas. El límite no cambia.
blocked-not-offered = Este archivo no se puede permitir por separado: { $file }. Vuelve a elegir las funciones editables.
finish-blocked = Archivos con ediciones bloqueadas: { $count }. Conectados con los permitidos: { $connected }

## 各系统自己的说法 · What each system calls things

menu-reveal-files = Mostrar en la carpeta
menu-reveal-finder = Mostrar en el Finder
tasks-open-in-files = Abrir en el gestor de archivos
tasks-open-in-finder = Abrir en el Finder
tasks-tests-can-only-run-unix = Las pruebas ejecutan un solo programa directamente, sin intérprete de comandos. Para un comando con tuberías o &&, ponlo en un archivo de script e indícalo aquí.
engine-installation-incomplete-unix = La instalación está incompleta: falta el programa coevon. Vuelve a instalar.
host-installation-incomplete-unix = La instalación está incompleta: falta el programa coevon-host. Vuelve a instalar.
mac-menu-file = Archivo
mac-menu-edit = Edición
mac-menu-view = Visualización
mac-menu-project = Proyecto
mac-menu-window = Ventana
mac-menu-help = Ayuda
mac-menu-about = Acerca de Coevon
mac-menu-services = Servicios
mac-menu-hide = Ocultar Coevon
mac-menu-others = Ocultar otros
mac-menu-all = Mostrar todo
mac-menu-quit = Salir de Coevon
mac-menu-close = Cerrar ventana
mac-menu-undo = Deshacer
mac-menu-redo = Rehacer
mac-menu-cut = Cortar
mac-menu-copy = Copiar
mac-menu-paste = Pegar
mac-menu-delete = Eliminar
mac-menu-select = Seleccionar todo
mac-menu-minimize = Minimizar
mac-menu-zoom = Zoom
mac-language-again = Vuelva a abrir Coevon para invertir también la disposición de la ventana
mac-menu-front = Traer todo al frente
mac-menu-sidebar = Mostrar u ocultar la barra lateral
mac-menu-decisions = Lo que te espera
first-map-drafted = Primer mapa esbozado. Fases: { $stages }, pasos: { $steps }, archivos de código: { $files }, alcanzados desde un paso: { $covered }, sin funciones: { $without }. { $seconds } s
first-map-overviewed = Vista de carpetas creada. Fases: { $stages }, pasos: { $steps }, carpetas: { $folders }, archivos: { $files }. { $seconds } s
setup-name-the-map = Indica primero el mapa del proyecto con --map <archivo>
setup-not-in-a-task = La conexión con las herramientas de código no se puede cambiar desde una tarea
setup-path-unsafe = La ruta tiene caracteres que un comando no puede contener con seguridad, así que no se puede instalar la protección de ediciones
setup-windsurf-apart = Windsurf guarda su configuración por persona. Ejecuta aparte: coevon connect --client windsurf --apply
