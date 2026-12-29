//! Lo que comparten las voces de sistema de Tiresias: la de SAPI 5 en Windows,
//! la de Speech Dispatcher en Linux y la de macOS.
//!
//! - [`preferencias`]: los ajustes que la persona guarda en un fichero de texto.
//! - [`guion`]: el texto con órdenes que entiende el motor, y sus marcas.
//! - [`opciones`]: los ajustes que enseñan los programas de Windows y de macOS.
//! - [`ssml`]: convierte SSML en un guion.

pub mod guion;
pub mod opciones;
pub mod preferencias;
pub mod ssml;
