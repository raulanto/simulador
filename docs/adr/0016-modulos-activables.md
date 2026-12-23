# ADR 0016: módulos del proyecto activables

- Estado: aceptada
- Fecha: 2026-12-23
- Esquema de proyecto: 29 (migración `v28_a_v29`: quien tenía «Gestionar usuarios» recibe «Administrar módulos»; los módulos de un proyecto viejo se detectan al abrirlo)
- Depende de: ADR 0001 (plataforma genérica), ADR 0011 a 0015 (costos, manufactura, envasado, compras y logística)

## Contexto

Cada fase agregó su pestaña, su icono, sus órdenes de consola y su paso en el motor. Un proyecto de servicios (banco, urgencias) veía envasado, eléctrico y OEE; un proyecto de cocción casera, compras y logística. Nadie podía decir «este proyecto no usa esto».

## Decisión

1. **Registro en el dominio** (`brew-core/src/modules/`): `ModuleId` estable en `snake_case`, nivel (`Tier::{Core, Base, Analysis, Plant}`), dependencias obligatorias (`requires`) y opcionales (`uses`), y lo que aporta (`Provides`: secciones de las barras, órdenes de consola, formas del editor de secuencias, categorías de Estadísticas, permisos y secciones de Configuración). El árbol está en `docs/modulos.md`.
2. **En el proyecto**: `Project::modules: Option<ModuleSet>`. `None` es «todos encendidos», como antes; así los fixtures y `Project::new` no cambian. `Project::module_on` siempre da verdadero para el núcleo.
3. **Reglas** (`modules::{closure, needed_for, dependents_of, enable, disable, problems}`):
   - activar un módulo enciende también lo que exige; un conjunto sin una dependencia se rechaza;
   - apagar un módulo apaga lo que depende de él, y `dependents_of` dice cuáles para avisar antes;
   - el núcleo no se apaga.
4. **Apagar no borra.** Los datos se quedan en el documento; el motor deja de simular el módulo (`Plant::tick` salta manufactura, envasado, compras y transporte apagados) y la consola rechaza sus órdenes con `ConsoleError::ModuleOff`. Al encenderlo vuelve todo.
5. **Comando y evento**: `EditCommand::SetModules { modules }` como `Edit::Modules` con deshacer, permiso `Permission::ManageModules`, evento `EventKind::ModulesChanged` con lo encendido y lo apagado.
6. **Conjuntos de arranque** (`modules::Preset`): Básico, Proceso completo, Manufactura, Servicios y Todo, ya cerrados con sus dependencias.
7. **Migración**: `brew_store::from_str` detecta los módulos de un documento de esquema menor a 29 con `modules::detect` sobre el proyecto ya leído (no sobre el JSON, para no duplicar reglas). Simulación e historial siempre, porque todo proyecto se podía correr y grabar. Las plantillas de fábrica declaran sus módulos.

## Consecuencias

- La interfaz (barras, Estadísticas, Primeros pasos, editor de secuencias, asistente y Configuración) lee el registro para ocultar lo apagado; eso es el bloque 2.
- `Provides` describe; la autoridad sigue en los comandos. Un módulo apagado no quita permisos a los roles.
- Agregar un módulo nuevo es una entrada en `MODULES` en el orden de `ModuleId` (la prueba `registry_in_order` lo vigila) y sus pruebas de ciclos y conjuntos.

## Alternativas descartadas

- **Banderas sueltas por módulo** (`Project::transport_on`…): no expresan dependencias ni sirven a la interfaz.
- **Borrar los datos al apagar**: hace irreversible un clic; pide confirmar cada vez y pierde trabajo.
- **Detectar los módulos en cada carga** sin guardarlos: un proyecto vacío nunca podría tener «Inventario» encendido para empezar a configurarlo.
