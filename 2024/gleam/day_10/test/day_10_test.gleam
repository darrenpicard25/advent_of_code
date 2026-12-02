import day_10
import gleeunit
import gleeunit/should

pub fn main() {
  gleeunit.main()
}

// gleeunit test functions end in `_test`
pub fn run_part_1_test_sample_data_1_test() {
  day_10.run_part_1("./data/sample_input_1.txt")
  |> should.equal(Ok("2"))
}

pub fn run_part_1_test_sample_data_2_test() {
  day_10.run_part_1("./data/sample_input_2.txt")
  |> should.equal(Ok("4"))
}

pub fn run_part_1_test_sample_data_3_test() {
  day_10.run_part_1("./data/sample_input_3.txt")
  |> should.equal(Ok("3"))
}

pub fn run_part_1_test_sample_data_4_test() {
  day_10.run_part_1("./data/sample_input_4.txt")
  |> should.equal(Ok("36"))
}

pub fn run_part_2_test_sample_data_5_test() {
  day_10.run_part_2("./data/sample_input_5.txt")
  |> should.equal(Ok("3"))
}

pub fn run_part_2_test_sample_data_6_test() {
  day_10.run_part_2("./data/sample_input_6.txt")
  |> should.equal(Ok("13"))
}

pub fn run_part_2_test_sample_data_7_test() {
  day_10.run_part_2("./data/sample_input_7.txt")
  |> should.equal(Ok("227"))
}

pub fn run_part_2_test_sample_data_8_test() {
  day_10.run_part_2("./data/sample_input_8.txt")
  |> should.equal(Ok("81"))
}
