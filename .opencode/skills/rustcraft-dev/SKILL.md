---
name: Guía de Desarrollo Rustcraft
description: Usa esta skill siempre que modifiques código, añadas sistemas o resuelvas bugs en el proyecto Rustcraft (juego en Rust).
---

# Guía de Desarrollo para Rustcraft

Rustcraft es un juego/motor en Rust. Cuando escribas o modifiques código en este proyecto, ten en cuenta las siguientes directrices:

1. **Rendimiento y Cero-Coste:**
   - Evita asignaciones de memoria (`allocations`, `String::from`, `clone()`) dentro de bucles críticos de renderizado o bucles de juego de alta frecuencia (game loop / tick).
   - Utiliza referencias y pré-asigna buffers o estructuras cuando sea posible.

2. **Manejo de Errores y Seguridad:**
   - Evita usar `.unwrap()` o `.expect()` en rutas críticas donde un fallo de datos pueda tumbar el juego; prefiere propagar errores con `Result` o manejar valores por defecto seguros mediante `unwrap_or`.
   - Minimiza el uso de bloques `unsafe`. Si se requieren por optimización de rendimiento o interoperabilidad, deben estar estrictamente documentados con comentarios que expliquen por qué son seguros.

3. **Estructura del Proyecto:**
   - Respeta la arquitectura existente bajo `src/` (sistemas, componentes, mundo, renderizado).
   - Ejecuta pruebas con `cargo test` y verifica que compile limpiamente con `cargo check` o `cargo build` antes de dar por finalizada una tarea.
