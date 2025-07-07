use rocket;
use std::io;
use std::net::{ SocketAddr, TcpListener, TcpStream};

use rand;

trait Summer {
fn summer(&self) { println!("esto es verano"); }}

struct Tup(i32  , i32);
struct Gen<T>{a:T , b:T}


enum Rec<List> {Cons(i32, Box<List>), Nill}

