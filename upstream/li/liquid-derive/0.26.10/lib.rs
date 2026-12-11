use liquid_core::model::{Value, ValueView};
use liquid_core::runtime::Runtime;
use liquid_core::{
    Display_filter, Expression, Filter, FilterParameters, FilterReflection, FromFilterParameters,
    ParseFilter,
};
use liquid_derive::{CoreObjectView, CoreValueView};

#[derive(Debug, liquid::ObjectView, liquid::ValueView)]
pub struct Item {
    pub name: String,
}

#[derive(Debug, CoreObjectView, CoreValueView)]
pub struct CoreItem<'a> {
    pub name: &'a str,
}

#[derive(Debug, FilterParameters)]
#[evaluated(Values)]
pub struct Arguments {
    #[parameter(description = "The number of items", arg_type = "integer")]
    count: Expression,
    #[parameter(description = "Optional name", arg_type = "str")]
    name: Option<Expression>,
}

#[derive(Clone, ParseFilter, FilterReflection)]
#[filter(
    name = "count",
    description = "Returns the given count",
    parameters(Arguments),
    parsed(CountFilter)
)]
pub struct Count;

#[derive(Debug, Display_filter, FromFilterParameters)]
#[name = "count"]
pub struct CountFilter {
    #[parameters]
    args: Arguments,
}

impl Filter for CountFilter {
    fn evaluate(&self, _: &dyn ValueView, runtime: &dyn Runtime) -> liquid_core::Result<Value> {
        let values: Values<'_> = self.args.evaluate(runtime)?;
        let _ = values.name;
        Ok(Value::scalar(values.count))
    }
}

pub fn inspect(item: &Item, core_item: &CoreItem<'_>) -> (Value, Value) {
    (item.to_value(), core_item.to_value())
}
