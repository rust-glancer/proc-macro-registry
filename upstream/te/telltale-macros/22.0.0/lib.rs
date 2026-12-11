use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender};
use telltale::{channel::Bidirectional, session, End, Message, Role, Roles, Send};

type Channel = Bidirectional<UnboundedSender<Label>, UnboundedReceiver<Label>>;

#[derive(Roles)]
pub struct Pair(Client, Server);

#[derive(Role)]
#[message(Label)]
pub struct Client(#[route(Server)] Channel);

#[derive(Role)]
#[message(Label)]
pub struct Server(#[route(Client)] Channel);

#[derive(Message)]
pub struct Request;

#[derive(Message)]
pub struct Response;

#[derive(Message)]
pub enum Label {
    Request(Request),
    Response(Response),
}

#[session]
pub type ClientSession = Send<Server, Request, End>;
