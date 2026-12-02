import day_02
import gleeunit
import gleeunit/should

pub fn main() {
  gleeunit.main()
}

// gleeunit test functions end in `_test`
pub fn run_part_1_test() {
  day_02.run_part_1("./data/input_sample.txt")
  |> should.equal(Ok("2"))
}

pub fn run_part_2_test() {
  day_02.run_part_2("./data/input_sample.txt")
  |> should.equal(Ok("4"))
}
