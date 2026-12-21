//! Pestañas de trabajo de Materiales, Lotes y Usuarios y roles: lo que antes se amontonaba en la
//! barra lateral, con espacio para buscar, filtrar y ver el detalle.

mod lots;
mod material_detail;
mod materials;
mod users;

pub use lots::lots_page;
pub use materials::materials_page;
pub use users::users_page;
