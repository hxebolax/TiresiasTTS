//! Tiresias: sintetizador de voz por formantes y reglas, escrito desde cero
//! para personas ciegas que usan lectores de pantalla.
//!
//! Capas, de abajo arriba:
//! - [`sintetizador`]: fuente glotal y filtros de formantes (genera el sonido).
//! - [`fonemas`]: inventario de sonidos y sus objetivos acústicos.
//! - [`acustica`]: duraciones, entonación y transiciones entre sonidos.
//! - [`melodia`]: la curva de entonación (tonos y niveles) de cada cláusula.
//! - [`tonos`]: qué tonos lleva cada palabra, aprendidos por idioma.
//! - [`plantillas`]: duración y movimiento de los parámetros de cada sonido según su contexto.
//! - [`idiomas`]: pronunciación, números, fechas y símbolos de cada idioma.
//! - [`timbre`]: si la «e» y la «o» tónicas son abiertas o cerradas.
//! - [`genero`]: género de los nombres que se cuentan («duas pastas»).
//! - [`cantidades`]: dinero, teléfonos, fechas y signos entre números.
//! - [`texto`]: normalización del texto (números, emojis, puntuación).
//! - [`motor`]: lo une todo y entrega el sonido en bloques.
//! - [`canto`]: interpreta partituras con una o varias voces.
//! - [`capi`]: interfaz en C para otros lenguajes (NVDA, Android, etc.).

pub mod abreviaturas;
pub mod acustica;
pub mod cantidades;
pub mod canto;
pub mod colas;
pub mod coletillas;
pub mod capi;
pub mod extranjerismos;
pub mod fonemas;
pub mod fuerza;
pub mod genero;
pub mod idiomas;
pub mod melodia;
pub mod motor;
pub mod lectura;
pub mod letras;
pub mod plantillas;
pub mod romanos;
pub mod siglas;
pub mod sintetizador;
pub mod texto;
pub mod tildes;
pub mod timbre;
pub mod tipografia;
pub mod tonos;
pub mod unidades;
pub mod voces;

#[cfg(target_os = "android")]
pub mod android;

/// Versión del motor.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
