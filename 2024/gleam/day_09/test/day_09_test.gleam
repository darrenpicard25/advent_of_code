import day_09
import gleeunit
import gleeunit/should

pub fn main() {
  gleeunit.main()
}

// gleeunit test functions end in `_test`
pub fn run_part_1_test() {
  day_09.run_part_1("./data/sample_input.txt")
  |> should.equal(Ok("14"))
}
