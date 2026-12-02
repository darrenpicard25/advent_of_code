import day_12
import gleeunit
import gleeunit/should

pub fn main() {
  gleeunit.main()
}

// gleeunit test functions end in `_test`
pub fn run_part_1_test_sample_data_1_test() {
  day_12.run_part_1("./data/sample_input_1.txt")
  |> should.equal(Ok("140"))
}

pub fn run_part_1_test_sample_data_2_test() {
  day_12.run_part_1("./data/sample_input_2.txt")
  |> should.equal(Ok("1930"))
}

pub fn run_part_2_test_sample_data_1_test() {
  day_12.run_part_2("./data/sample_input_1.txt")
  |> should.equal(Ok("80"))
}
