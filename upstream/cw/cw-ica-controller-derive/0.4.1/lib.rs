use cw_ica_controller::helpers::ica_callback_execute;
use cw_ica_controller::types::callbacks::IcaControllerCallbackMsg;

#[ica_callback_execute]
#[derive(Clone)]
pub enum ExecuteMsg {
    Start { id: u64 },
    Stop,
}

pub fn callback(message: IcaControllerCallbackMsg) -> ExecuteMsg {
    ExecuteMsg::ReceiveIcaCallback(message)
}

#[ica_callback_execute]
pub enum GenericMsg<T>
where
    T: Clone,
{
    Send(T),
}
