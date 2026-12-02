import day_17
import gleeunit
import gleeunit/should

pub fn main() {
  gleeunit.main()
}

// gleeunit test functions end in `_test`
pub fn run_part_1_test_sample_data_test() {
  day_17.run_part_1("./data/sample_input.txt")
  |> should.equal(Ok("7"))
}
