import day_07
import gleeunit
import gleeunit/should

pub fn main() {
  gleeunit.main()
}

// gleeunit test functions end in `_test`
pub fn run_part_1_test() {
  day_07.run_part_1("./data/sample_input.txt")
  |> should.equal(Ok("3749"))
}

pub fn run_part_2_test() {
  day_07.run_part_2("./data/sample_input.txt")
  |> should.equal(Ok("11387"))
}
