<div align="center">

# Gobierno del almacenamiento en Win11

**Una agent skill que libera espacio en tu unidad C y luego decide dónde debe ir cada cosa en el resto de tu PC.**

[![Agent Skill](https://img.shields.io/badge/format-Agent%20Skill-6e40c9)](../skills/win11-storage-governance/SKILL.md)
[![License: MIT](https://img.shields.io/badge/license-MIT-2ea44f)](../LICENSE)

[English](../README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · **Español**

</div>

## Empezar

Pega esto en cualquier agente de IA que pueda leer la web (Claude Code, Codex, Cursor y otros):

```text
Lee https://github.com/Nongfsq/win11-storage-governance-kit y sigue skills/win11-storage-governance/SKILL.md. Planifica el almacenamiento de mi Windows 11: limpia la unidad C y decide en qué otras unidades debe ir lo que se mueva. Pregúntame antes de revisar o cambiar cualquier cosa en este equipo.
```

Para dejarla instalada como skill para la próxima vez:

```text
Instala como agent skill la carpeta skills/win11-storage-governance de https://github.com/Nongfsq/win11-storage-governance-kit en tu directorio de skills y avísame cuando esté lista.
```

## Qué hace

- **Primero mira el equipo entero.** Discos, particiones, espacio libre y qué ocupa sitio, para que todo acabe en el lugar correcto.
- **Se adapta a tu hardware.** Un solo SSD o varias unidades, con o sin Dev Drive.
- **Solo mueve lo que vale la pena** y siempre copia, verifica y después borra.
- **Conoce las trampas:** carpetas del sistema de Windows, lanzadores de juegos y ajustes de caché que siguen apuntando a rutas antiguas.

## Seguridad

Solo propone planes hasta que le pidas más. Nunca toca a mano las carpetas del sistema de Windows y nunca borra nada antes de verificar la copia.

## Apoyo

Si este proyecto te ayuda, puedes [invitarme a un café](https://buymeacoffee.com/frankmenger).

## Licencia

[MIT](../LICENSE)
