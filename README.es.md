<div align="center">

# 🗺️ Coevon v1.1

[English](README.md) · [简体中文](README.zh-CN.md) · **Español** · [Français](README.fr.md) · [Русский](README.ru.md) · [العربية](README.ar.md)

### Convierte cualquier código fuente en un *mapa de arquitectura vivo*: un banco de trabajo multi-agente local-first impulsado por la arquitectura.

**Deja de permitir que los agentes de IA programen a ciegas y editen archivos fuera de su alcance.**  
Señala un paso de negocio o una interfaz de hardware/API en el mapa, describe lo que necesitas en lenguaje natural, despacha múltiples agentes en worktrees de Git aislados con límites de rol estrictos, verifica con evidencia real de código/Git/pruebas y aprueba explícitamente la fusión fast-forward.

[![Platform](https://img.shields.io/badge/Platform-Windows%20x64-0078D6?style=flat-square&logo=windows)](https://github.com)
[![Core](https://img.shields.io/badge/Core-Rust%20%2B%20WinUI%203%20%2B%20Win2D-DEA584?style=flat-square&logo=rust)](https://github.com)
[![Protocol](https://img.shields.io/badge/MCP-Cursor%20%7C%20Claude%20Code%20%7C%20Codex-6E40C9?style=flat-square)](https://modelcontextprotocol.io)
[![Release](https://img.shields.io/badge/Release-v1.1.0-2EA44F?style=flat-square)](https://github.com/rockpunkgod/coevon/releases/tag/v1.1.0)
[![Local-First](https://img.shields.io/badge/Privacy-Local--First%20%26%20Zero%20Silent%20Git-1F6FEB?style=flat-square)](#3-%EF%B8%8F-barreras-de-ingeniería-reales-sin-depender-de-prompts)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache_2.0-blue?style=flat-square)](LICENSE)

[Puntos clave](#-puntos-clave) · [Flujo de trabajo](#-de-una-petición-en-lenguaje-natural-a-un-merge-seguro) · [Capturas](#-capturas-de-pantalla) · [Rendimiento](#-rendimiento-medido) · [Inicio rápido](#-inicio-rápido) · [MCP](#-integración-nativa-mcp-cursor--claude-code--codex)

</div>

---

https://github.com/user-attachments/assets/72c7f2d2-0ae1-48fd-9e57-01f8b3dfb221

---

## 💡 ¿Por qué Coevon?

Los agentes de IA escriben código muy rápido, pero cuando el proyecto crece aparecen los problemas reales:

| Programación tradicional con IA | Con Coevon v1.1 |
| --- | --- |
| Los diagramas de arquitectura quedan obsoletos el mismo día | **Anclas de código Schema 2**: cada paso e interfaz se vincula a símbolos reales y grafos de llamadas; la deriva se detecta automáticamente |
| Cambiar una función oculta su radio de impacto real | **Análisis de impacto en vivo (`impact`)**: resalta pasos aguas arriba/abajo, periféricos, bases de datos, APIs y responsables en un clic |
| Los agentes modifican archivos ajenos o aprueban su propio trabajo | **Propiedad por rol + Bloqueo fuera de alcance + Revisión independiente de solo lectura**: verificado con diffs reales de Git |
| Varios agentes colisionan en el mismo directorio; los límites de cuota borran el progreso | **Git Worktree aislado por tarea + Reanudación / Relevo entre modelos**: detén y conserva checkpoints, o pasa el relevo a otro modelo |
| Riesgo de `commit`, `stash` o `rebase` silenciosos | **Cero mutaciones silenciosas de Git**: nunca confirma ni fusiona a escondidas; tú revisas los diffs y confirmas el merge fast-forward |

> **Auto-hospedado desde el principio**: Coevon se construye a *sí mismo* usando su propio [`docs/arch-map.json`](docs/arch-map.json), despachando, revisando y fusionando sus propias funciones en worktrees aislados.

---

## 🚀 Destacados de v1.1

- **🪶 Modo ligero por defecto + cualquier Agent**: copia órdenes de cambio con alcance exacto para Claude Code, Codex o Cursor; los cambios del workspace se iluminan al instante en el mapa y en la página **Cambios** (dentro/fuera de alcance). El flujo estricto con worktrees se activa como extensión opcional.
- **🌐 Mapa de sistema multi-repositorio y Biblioteca de módulos**: conecta múltiples repositorios deduciendo 6 tipos de enlaces entre repos (HTTP, colas/temas, IPC, `.proto`/headers, paquetes, tramas CAN/serie), traza el impacto entre repos y compara módulos lado a lado.
- **🧩 Ensamblaje y adaptación multi-repositorio**: selecciona módulos en la **Bandeja de ensamblaje** (*usar tal cual*, *adaptar* o *referencia*) y genera una orden acotada registrando el commit de origen.
- **🌍 Interfaz bilingüe en vivo con Mozilla Fluent**: cambio instantáneo **Chino / Inglés** sin reiniciar (las otras 4 lenguas de la ONU están en curso).

- **⚡ Primer mapa en segundos sin LLM (`coevon first-map`)**: genera un mapa completo, explorable y verificado por `coevon check` en **2,8–8,2 s** sin llamadas a modelos ni internet (verificado en 7 repositorios reales: `rustls` 2,8 s, `pip` 5,0 s, `tokio` 5,1 s, `libjpeg-turbo` 5,5 s, `networkx` 6,8 s, `mitmproxy` 8,2 s).
- **🔬 Desglose infinito por capas (Mapa → Etapa / Paso / Interfaz → Función → Código)**: haz doble clic para bajar hasta cualquier función y su grafo de llamadas con barra de ruta (`Esc` / `Alt+←`), plegado inteligente de utilidades frecuentes y resaltado en vivo de cada función modificada.
- **✍️ Refinamiento paso a paso por Agent (`arch-map.update.json`)**: revisa, acepta o rechaza cada cambio de nombre, descripción o agrupación con validación automática.
- **🧭 Control total**: veredictos por criterio, comparación planificado vs. modificado, bandeja de decisiones pendientes, reversión de merge en un clic y control de uso/límites.

---

## ✨ Puntos clave

### 1. 🗺️ Un mapa de arquitectura vivo, no diagramas estáticos
- **Diseño semántico de negocio**: flujos principales en columnas de izquierda a derecha, etapas secundarias debajo, carriles de ejecución (hilos, ISR, tareas RTOS, servicios, hosts de plugins) y módulos de interfaz (periféricos, DMA, NVIC, bases de datos, APIs, herramientas MCP).
- **Respaldado por hechos reales del código**: integra **CBM 0.9.0** y **clangd** (con `compile_commands.json` real y drivers ARM GCC) para clasificar cada ancla como `verified`, `relocated`, `changed`, `ambiguous` o `missing`.
- **Importación automática desde configuraciones reales**: **STM32CubeMX `.ioc`**, **VS Code `package.json`**, **`manifest.json`** (navegador/Obsidian/Figma), **plugins de Claude Code**, **DeviceTree `.dts/.overlay`**, **`pyproject.toml`** y **Docker Compose**.
- **Gestión de funciones sin mapear**: detecta funciones nuevas o modificadas fuera del mapa para asignarlas a un paso o excluirlas explícitamente.

### 2. 🎯 Petición de negocio → Especificación congelada → Ejecución multi-agente
- **Pide en lenguaje natural**: haz clic en **«+ Petición de negocio»**, revisa la propuesta (objetivos, flujo de uso, criterios de aceptación, desglose técnico plegable) e itera con comentarios versionados.
- **Cesta unificada y Revisión final de despacho**: muestra roles, patrones de archivos, modelos, nivel de razonamiento, límites de envío de datos y comprobaciones previas de Git/motor/Guard. **Al confirmar, todo queda congelado** (ID de tarea, revisión del mapa, prompts, modelos y alcance).
- **Roles y modelos desacoplados**: compatible con **Codex**, **Claude Code** y **Gemini 4 Neon** (vía Antigravity CLI). Las plantillas de roles se configuran por proyecto; las personas siempre deciden.
- **Reanudación y relevo entre agentes**: al detenerse o alcanzar límites de cuota, el worktree y los checkpoints se conservan para reanudar o transferir la etapa a otro modelo.

### 3. 🛡️ Barreras de ingeniería reales (sin depender de prompts)
- **Git Worktree aislado por tarea**: un escritor por worktree y ejecución paralela sin conflictos entre worktrees independientes.
- **Detección de ediciones fuera de alcance**: compara los diffs reales de Git contra las reglas de propiedad de cada rol y marca cualquier infracción en rojo.
- **Revisión independiente de solo lectura y evidencia vinculada**: ningún implementador puede aprobarse a sí mismo. Vincula reportes **JUnit XML** (`classname::name`) y capturas **CAN / serie / logs** a cada paso o módulo.
- **Claude Proxy Guard y aislamiento de entorno**: valida el proxy local y el firewall de Windows; limpia variables externas `ANTHROPIC_*` / `CLAUDE_CODE_USE_*`, resuelve alias a modelos oficiales exactos y verifica ambos extremos.
- **Descubrimiento sin configuración de Gemini CLI (`agy.exe`) y verificación SHA-256**: localiza `agy.exe` (incluidos enlaces entre discos), desactiva su auto-actualización en cada llamada (`AGY_CLI_DISABLE_AUTO_UPDATE=true`) y comprueba el hash SHA-256 antes de revisar.
- **Commit explícito y merge fast-forward**: revisa cada diff en el Centro de Tareas (o abre el worktree en VS Code con un clic) y confirma el merge explícitamente.

### 4. 🖥️ Experiencia nativa Windows 11 × Núcleo Rust
Arquitectura limpia en tres procesos: **`coevon-desktop.exe`** (WinUI 3 + Win2D), **`coevon-host.exe`** (reglas, estado, SQLite y filtrado de credenciales en Rust) y **`coevon.exe`** (CLI + servidor MCP en Rust).
- Materiales nativos Mica/Acrylic, modo claro/oscuro, divulgación progresiva **L0 / L1 / L2**, panel de chat con **73%** de área de lectura, soporte de movimiento reducido y alto DPI.
- **Cero dependencias previas**: el ZIP de Windows incluye todos los runtimes (sin instalar Python ni .NET SDK), junto con `coevon-install.exe` para instalación aislada, verificación SHA-256 y `rollback` en un comando.

### 5. 🔌 Servidor MCP nativo y exportación HTML offline
- Conecta **Cursor, Claude Code y Codex** mediante `coevon mcp-config` (`where`, `impact`, `owners`, `criteria`, `claim`, `progress`, `question`, `proposal` y `--read-only`).
- Exporta mapas interactivos offline de un solo archivo con `coevon build --html`.

---

## 🔄 De una petición en lenguaje natural a un merge seguro

```mermaid
flowchart LR
    A["🗺️ Selección en mapa / Petición"] --> B["📋 Revisión de propuesta y feedback"]
    B --> C["🔒 Revisión final\nCongelar alcance · Roles · Modelos · Preflight"]
    C --> D["🌿 Git Worktree aislado\nCodex / Claude / Gemini por rol"]
    D --> E["🔍 Auditoría + Revisión solo lectura\nGit Diff · Propiedad · JUnit/CAN · Anclas"]
    E -->|Rechazar con orden de cambio| D
    E -->|Aprobar y firmar recibo| F["✅ Revisión humana y FF-Merge explícito"]
```

---

## 📸 Capturas de pantalla

| Mapa vivo y estado de tareas | Propuesta de negocio y chat |
| :---: | :---: |
| ![Mapa vivo](docs/assets/run-map-wide.png) | ![Propuesta](docs/assets/plan.png) |
| **Revisión final de despacho** | **Centro de tareas (Modo oscuro)** |
| ![Revisión final](docs/assets/review-checked.png) | ![Centro de tareas](docs/assets/accepted.png) |
| **Bloqueo fuera de alcance y evidencia** | **Clasificación y merge explícito** |
| ![Fuera de alcance](docs/assets/violation.png) | ![Merge explícito](docs/assets/merge-ready.png) |

---

## ⚡ Rendimiento medido

Mediciones reales en la misma máquina Windows 11 x64:

### Latencia de consultas CLI (Rust Release vs Python original)

| Conjunto de datos | Comando | Python original (Mediana) | **Coevon v1.0 Rust (Mediana)** | Mejora |
| --- | --- | ---: | ---: | ---: |
| Mapa del repo (19 nodos) | `where` | 2,356.7 ms | **29.4 ms** | **~80×** |
| Mapa del repo (19 nodos) | `impact` | 2,271.5 ms | **23.8 ms** | **~95×** |
| Mapa grande (100 nodos) | `impact` | 270.1 ms | **38.1 ms** | **~7.1×** |
| Mapa XL (1,000 nodos) | `where` | 963.9 ms | **117.9 ms** | **~8.2×** |
| Mapa XL (1,000 nodos) | `impact` | 609.5 ms | **48.6 ms** | **~12.5×** |

### Tiempos de cuadro en lienzo y recursos (Ventana real A/B)

| Escenario (Nodos / Monitor) | p95 (v1.0 / Original) | p99 (v1.0 / Original) | Picos >25 ms (v1.0 / Original) |
| --- | ---: | ---: | ---: |
| 19 nodos (240 Hz) | **8.33 ms** / 8.34 ms | **12.5 ms** / 16.7 ms | **0** / 0–2 |
| 100 nodos (75 Hz) | **8.35 ms** / 8.35 ms | **8.4 ms** / 12.5 ms | **0–2** / 0 |
| 1,000 nodos (240 Hz) | **8.33 ms** / 12.50 ms | **8.3 ms** / 20.8 ms | **0–2** / 14 |
| 1,000 nodos (75 Hz) | **8.34 ms** / 8.40 ms | **8.4 ms** / 16.7 ms | **0–1** / 14–16 |

- Zoom fluido **15%–250%** (118 niveles verificados píxel a píxel), Git en segundo plano sin robar foco (**35.26 s → 2.40–2.49 s**, ~14× más rápido), **0 Mcycles / 0 redibujos** en reposo durante 10 s y cierre limpio en ~**155 ms**.

---

## 🚀 Inicio rápido

Instalación con una sola línea en macOS, Linux o Windows; después, `coevon map .` dibuja el repositorio y `coevon mcp-config` conecta Claude Code, Codex y Cursor:

```sh
# macOS / Linux
curl -fsSL https://rockpunkgod.github.io/coevon/install.sh | sh

# Windows (PowerShell)
irm https://rockpunkgod.github.io/coevon/install.ps1 | iex

coevon map .
coevon mcp-config
```

[`Coevon-1.1.0-windows-x86_64.zip`](https://github.com/rockpunkgod/coevon/releases/download/v1.1.0/Coevon-1.1.0-windows-x86_64.zip) · [SHA-256](https://github.com/rockpunkgod/coevon/releases/download/v1.1.0/Coevon-1.1.0-windows-x86_64.zip.sha256) · [OFFLINE.md](packaging/windows/OFFLINE.md)

```powershell
# Instalación en directorio aislado (sin Python ni .NET SDK previos)
.\coevon-install.exe --root D:\Program\Coevon install
& 'D:\Program\Coevon\Coevon.exe' verify

# Reversión instantánea a la versión anterior
# & 'D:\Program\Coevon\Coevon.exe' rollback
```

```powershell
# Mapear un proyecto nuevo
$project = 'D:/Projects/my-app'
& 'D:\Program\Coevon\Coevon.exe' launch --cli -- --repo $project first-map --out my-app.json
& 'D:\Program\Coevon\Coevon.exe' launch --cli -- --repo $project --map my-app.json build --html
& 'D:\Program\Coevon\Coevon.exe' launch --cli -- --repo $project --map my-app.json open
```

---

## 🔌 Integración nativa MCP (Cursor / Claude Code / Codex)

```json
{
  "mcpServers": {
    "coevon": {
      "command": "D:/Program/Coevon/Coevon.exe",
      "args": ["launch", "--cli", "--","--map", "D:/Projects/my-app/docs/arch-map.json", "--repo", "D:/Projects/my-app", "mcp", "--agent", "Codex", "--read-only"]
    }
  }
}
```

---

## 🧪 Verificación y límites transparentes

- **14** puertas de código y paridad aprobadas (`cargo fmt`, `clippy -D warnings`, **79** pruebas Rust, **50** pruebas de contrato Python).
- **27 suites (240+ checks)** pruebas reales de automatización de interfaz en Windows aprobadas + ensayos de instalación, actualización y reversión.
- **Límites conocidos**: se recomienda probar primero en un directorio aislado sobre una copia del proyecto; la planificación en vivo con Codex está verificada y el flujo completo en vivo con Claude sigue en validación. Los paquetes portables aún no tienen firma de código.

---

## 📄 Licencia

Distribuido bajo la [Licencia Apache 2.0](LICENSE). Los componentes de terceros incluidos en los paquetes de lanzamiento mantienen sus respectivas licencias.

---

<div align="center">

### ⭐ ¿Te resulta útil Coevon? ¡Dale una estrella!

Si estás cansado de que los agentes de IA pierdan el contexto arquitectónico o editen archivos fuera de alcance, **marca este repositorio con una estrella** y comparte tu stack en un Issue.

</div>
