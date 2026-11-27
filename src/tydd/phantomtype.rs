use std::marker::PhantomData as Marker;

pub struct Door<T> {
    _status: Marker<T>,
}

pub struct Open;
pub struct Closed;

// Only an open door can be closed
impl Door<Open> {
    pub fn close() -> Door<Closed> {
        Door { _status: Marker }
    }
    pub fn slam() -> Door<Closed> {
        println!("SLAM!");
        Door { _status: Marker }
    }
}

// Only a closed door can be opened
impl Door<Closed> {
    pub fn close() -> Door<Open> {
        Door { _status: Marker }
    }
}

// Any door can be knocked on
impl<T> Door<T> {
    pub fn knock() {
        println!("Tap tap tap.... No response");
    }
}
