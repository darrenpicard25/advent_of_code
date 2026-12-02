import day_11
import gleeunit
import gleeunit/should

pub fn main() {
  gleeunit.main()
}

// gleeunit test functions end in `_test`
pub fn run_part_1_test_sample_data_1_test() {
  day_11.run_part("./data/sample_input_1.txt", 1)
  |> should.equal(Ok("7"))
}

pub fn run_part_1_test_sample_data_2_test() {
  day_11.run_part("./data/sample_input_2.txt", 6)
  |> should.equal(Ok("22"))
}

pub fn run_part_1_test_sample_data_2_25_times_test() {
  day_11.run_part("./data/sample_input_2.txt", 25)
  |> should.equal(Ok("55312"))
}
