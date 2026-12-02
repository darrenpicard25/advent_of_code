import day_08
import gleeunit
import gleeunit/should

pub fn main() {
  gleeunit.main()
}

// gleeunit test functions end in `_test`
pub fn run_part_1_test() {
  day_08.run_part_1("./data/sample_input.txt")
  |> should.equal(Ok("14"))
}

pub fn run_part_2_input_1_test() {
  day_08.run_part_2("./data/sample_input.txt")
  |> should.equal(Ok("34"))
}

pub fn run_part_2_input_2_test() {
  day_08.run_part_2("./data/sample_input_2.txt")
  |> should.equal(Ok("9"))
}
