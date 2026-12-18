use optative::{Lifecycle, OptativeSet, Reconcile};
use optative_derive::{Ephemeral, lifecycle_trace};
use std::{convert::Infallible, fmt};

struct Tracked(String);

impl fmt::Display for Tracked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[lifecycle_trace]
impl Lifecycle for Tracked {
    type Key = String;
    type State = ();
    type Context = ();
    type Output = ();
    type Error = Infallible;

    fn key(&self) -> String {
        self.0.clone()
    }

    fn enter(self, _ctx: &mut (), _output: &mut ()) -> Result<(), Self::Error> {
        Ok(())
    }

    fn reconcile_self(
        self,
        _state: &mut (),
        _ctx: &mut (),
        _output: &mut (),
    ) -> Result<(), Self::Error> {
        Ok(())
    }

    fn exit(_: (), _ctx: &mut (), _output: &mut ()) -> Result<(), Self::Error> {
        Ok(())
    }

    fn display_name(&self) -> String {
        self.0.clone()
    }
}

#[derive(Ephemeral)]
struct Pool {
    #[reconciler(output = events)]
    set: OptativeSet<Tracked>,
    events: (),
}
