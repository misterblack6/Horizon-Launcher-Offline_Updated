# Horizon Offline · Edición de MrblackDev

Fork independiente del lanzador de [Horizon](https://github.com/horizon-rust/horizon), un proyecto escrito en Rust. Permite guardar un perfil local y jugar en una instancia de Horizon con tu propia copia de **Minecraft Java Edition 26.4.1**, sin iniciar sesión en Microsoft en cada partida.

> **Este proyecto no es un producto oficial de Minecraft. Mojang y Microsoft no lo aprueban ni están asociados con él.** Esta edición se mantiene de forma independiente del equipo de Horizon y de gerdaroot.

**Responsable del fork** · MrblackDev  ·  **Contacto** · [elsenorblack88@gmail.com](mailto:elsenorblack88@gmail.com)

## Qué cambia respecto al fork anterior

[gerdaroot/Horizon-Offline-Launcher](https://github.com/gerdaroot/Horizon-Offline-Launcher) ya ofrecía perfiles sin conexión. Esta edición adapta ese flujo a una base más reciente de Horizon. Las versiones de la tabla corresponden al juego.

| Proyecto | Versión de Minecraft | Perfiles locales |
| --- | --- | --- |
| [Horizon Offline Launcher de gerdaroot](https://github.com/gerdaroot/Horizon-Offline-Launcher) | 26.3 | Sí |
| Horizon Offline de MrblackDev | **26.4.1** | Sí, desde la ventana y la consola |

**Modificaciones del 26 de diciembre de 2026.** Esta edición adapta la selección y persistencia de perfiles, la preparación desde una instalación local o un JAR compatible y el inicio de Horizon sin solicitar un token de Microsoft para el perfil local. Conserva las cuentas Microsoft guardadas. El editor de apariencias del fork anterior queda fuera de esta edición.

## Antes de empezar

- Necesitas una licencia válida y tu propia instalación de Minecraft Java Edition **26.4.1**. Instala esa versión con el lanzador oficial y ábrela una vez. El JAR de 26.3 es incompatible.
- El perfil local sirve para jugar en mundos individuales y en servidores que admitan jugadores sin sesión autenticada. No acredita la titularidad del juego ni da acceso a servidores que verifiquen la cuenta.
- La primera preparación puede necesitar Internet para obtener Horizon, Java, bibliotecas, metadatos y otros componentes. Crea y prueba la instancia antes de desconectarte.
- La descarga del cliente desde Mojang y las instancias de Java convencional requieren una cuenta habilitada. Para usar el inicio de sesión de Microsoft en una compilación propia, consulta la [configuración de Microsoft](docs/microsoft-account.md).

## Compilar en Windows

Instala [Rust y Cargo](https://rustup.rs/) y las herramientas de compilación de Visual Studio con C++ y el SDK de Windows. Abre PowerShell en la raíz de este repositorio y ejecuta lo siguiente.

```powershell
cargo build --locked --manifest-path launcher/Cargo.toml
.\launcher\target\debug\horizon-launcher.exe
```

La compilación de desarrollo evita la actualización automática del lanzador. El instalador del proyecto Horizon original distribuye una edición distinta.

## Crear un perfil local

1. Selecciona una instancia de **Horizon**.
2. Abre **Ajustes → Cuenta → Perfil sin conexión**. Escribe un nombre de 3 a 16 caracteres con letras de la A a la Z, mayúsculas o minúsculas, números o guiones bajos. Por ejemplo, `Builder_1`.
3. Pulsa **Jugar sin conexión** para guardar y seleccionar el perfil.
4. Vuelve a **Inicio**. Selecciona tu carpeta de Minecraft o usa **Elegir JAR…** para indicar el archivo de la versión 26.4.1.
5. Pulsa **Preparar y jugar**. Si ya preparaste la instancia, pulsa **Jugar**.

Para comprobar que el perfil se guardó, cierra el lanzador, vuelve a abrirlo y revisa el nombre seleccionado en la barra superior.

### Desde PowerShell

Con la ventana cerrada, estos comandos crean el perfil, muestran la selección y preparan la instancia desde la instalación predeterminada de Windows. Si usas otra carpeta, cambia la ruta de `--minecraft`. Si ya preparaste la instancia, omite la línea de `prepare`.

```powershell
$launcher = ".\launcher\target\debug\horizon-launcher.exe"
& $launcher account offline Builder_1
& $launcher --json account list
& $launcher prepare --minecraft "$env:APPDATA\.minecraft"
& $launcher play
```

### Comprobar los cambios

```powershell
cargo check --locked --manifest-path launcher/Cargo.toml --tests
cargo test --locked --manifest-path launcher/Cargo.toml --test owner_gate
```

Las [pruebas de integración](launcher/tests/owner_gate.rs) cubren la selección del perfil y los requisitos de preparación y descarga. Para verificar el juego de principio a fin necesitas tu propia instalación compatible.

## Créditos y licencias

- [Horizon](https://github.com/horizon-rust/horizon) fue fundado por Ludovic Marie y desarrollado por el equipo de Horizon y [sus colaboradores](https://github.com/horizon-rust/horizon/graphs/contributors). Consulta también los [créditos de la etapa de GitLab](docs/gitlab-period-credits.md).
- [gerdaroot](https://github.com/gerdaroot/Horizon-Offline-Launcher) desarrolló la versión offline de referencia. Se conserva su [aviso MIT completo](LICENSES/Horizon-Offline-Launcher-MIT.txt).
- MrblackDev mantiene la adaptación para la base 26.4.1. Esta edición se distribuye bajo la [GNU LGPL versión 3 o posterior](LICENSE), que incorpora los términos de la [GNU GPL versión 3](LICENSES/GPL-3.0.txt). El código anterior al cambio de licencia de Horizon sigue disponible bajo [MIT](LICENSES/MIT.txt). Los componentes de terceros conservan sus [licencias respectivas](THIRD_PARTY_NOTICES.md).

El repositorio no incluye el juego de Mojang. No subas archivos del juego, recursos extraídos, cuentas ni credenciales en tus contribuciones o informes de errores. Consulta el [EULA de Minecraft](https://www.minecraft.net/en-us/eula) y sus [pautas de uso](https://www.minecraft.net/en-us/usage-guidelines).
