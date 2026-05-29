use crate::ipo::{AepeIpoInput, AepeIpoOutput, AepeRuntime, Result, process};

pub fn orch<'a, R: AepeRuntime>(runtime: &R, input: AepeIpoInput<'a>) -> Result<AepeIpoOutput<'a>> {
    process(runtime, input)
}
