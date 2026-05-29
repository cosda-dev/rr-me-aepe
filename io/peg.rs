#![allow(dead_code)]

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AepePegIngress<'a> {
    pub route: &'a str,
    pub actor_id: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AepePegEgress<'a> {
    pub route: &'a str,
    pub emitted_ref: &'a str,
}
