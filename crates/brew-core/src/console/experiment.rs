//! «experimento ejecutar NOMBRE» y «experimento estado»: las réplicas las corre la interfaz.

use super::{ConsoleError, Request};
use crate::Project;

pub(super) fn parse(rest: &[&str], project: &Project) -> Result<Request, ConsoleError> {
    match rest {
        [] | ["estado"] => Ok(Request::ExperimentStatus),
        ["ejecutar", name @ ..] if !name.is_empty() => {
            let name = name.join(" ");
            project
                .experiments
                .by_name(&name)
                .map(|e| Request::RunExperiment(e.id.clone()))
                .ok_or(ConsoleError::UnknownTag(name))
        }
        ["ejecutar"] => Err(ConsoleError::Missing("el nombre del experimento")),
        [other, ..] => Err(ConsoleError::Invalid((*other).into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ElementId;
    use crate::experiment::Experiment;

    #[test]
    fn runs_by_name_and_asks_status() {
        let mut p = Project::new("x");
        p.experiments
            .list
            .push(Experiment::new(ElementId::new("exp-001"), "Base fría"));
        assert_eq!(
            parse(&["ejecutar", "base", "FRÍA"], &p),
            Ok(Request::RunExperiment(ElementId::new("exp-001")))
        );
        assert_eq!(parse(&["estado"], &p), Ok(Request::ExperimentStatus));
        assert!(parse(&["ejecutar", "otro"], &p).is_err());
        assert!(parse(&["ejecutar"], &p).is_err());
    }
}
