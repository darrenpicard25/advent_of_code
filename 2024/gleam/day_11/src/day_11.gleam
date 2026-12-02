import gleam/int
import gleam/io
import gleam/list
import gleam/otp/task
import gleam/result
import gleam/string
import simplifile

pub fn main() {
  run_part("./data/input.txt", 25)
  |> result.unwrap("Failed")
  |> string.append(to: "Part 1: ")
  |> io.println

  run_part("./data/input.txt", 75)
  |> result.unwrap("Failed")
  |> string.append(to: "Part 2: ")
  |> io.println

  io.print("Done")
}

pub fn run_part(
  input_file_path: String,
  blink_count: Int,
) -> Result(String, String) {
  use data <- result.try(parse_input(input_file_path))

  list.map(data, fn(initial_number) {
    task.async(fn() {
      list.range(0, blink_count - 1)
      |> list.fold([initial_number], fn(acc, _) {
        list.map(acc, fn(number) { blink(number) })
        |> list.flatten
      })
    })
  })
  |> task.try_await_all(100_000)
  |> result.all
  |> result.replace_error("Failed to await all")
  |> result.map(fn(a) {
    list.flatten(a)
    |> list.length
    |> int.to_string
  })
}

fn blink(number: Int) -> List(Int) {
  let stringified_number = int.to_string(number)
  let number_length = string.length(stringified_number)
  case stringified_number, number_length {
    "0", _ -> [1]
    num, len if len % 2 == 0 -> {
      let assert Ok(first_num) =
        int.base_parse(string.slice(num, 0, len / 2), 10)
      let assert Ok(second_num) =
        int.base_parse(string.slice(num, len / 2, len / 2), 10)

      [first_num, second_num]
    }
    _, _ -> [number * 2024]
  }
}

fn parse_input(input_file_path: String) -> Result(List(Int), String) {
  use data <- result.try(result.replace_error(
    simplifile.read(input_file_path),
    "Failed to read file",
  ))

  string.trim(data)
  |> string.split(" ")
  |> list.map(int.base_parse(_, 10))
  |> result.all
  |> result.replace_error("Failed to parse input")
}
