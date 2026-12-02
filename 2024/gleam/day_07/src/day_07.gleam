import gleam/int
import gleam/io
import gleam/list
import gleam/otp/task
import gleam/result
import gleam/string
import simplifile

pub fn main() {
  run_part_2("./data/input.txt")
  |> result.unwrap("Failed")
  |> string.append(to: "Part 2: ")
  |> io.println

  run_part_1("./data/input.txt")
  |> result.unwrap("Failed")
  |> string.append(to: "Part 1: ")
  |> io.println

  io.print("Done")
}

pub fn run_part_1(input_path: String) -> Result(String, String) {
  use data <- result.try(parse_input(input_path))

  let operators = [int.add, int.multiply]

  let result = do_the_thing(data, operators)

  Ok(int.to_string(result))
}

pub fn run_part_2(input_path: String) -> Result(String, String) {
  use data <- result.try(parse_input(input_path))

  let operators = [int.add, int.multiply, string_combine]

  let result = do_the_thing(data, operators)

  Ok(int.to_string(result))
}

fn do_the_thing(
  data: List(#(Int, List(Int))),
  operators: List(fn(Int, Int) -> Int),
) -> Int {
  list.map(data, fn(equation) {
    task.async(fn() {
      let #(total, operands) = equation
      // io.println("Async Operation starting for: " <> int.to_string(total))

      let operator_combinations =
        list.repeat(operators, list.length(operands) - 1)
        |> list.flatten
        |> list.combinations(list.length(operands) - 1)

      let chunk_size = list.length(operator_combinations) / 10

      let assert Ok(can_make_total) =
        list.sized_chunk(operator_combinations, chunk_size)
        |> list.map(fn(chunk) {
          task.async(fn() {
            list.any(chunk, fn(operators) {
              let assert [first, ..rest] = operands
              apply_equation(first, rest, operators) == total
            })
          })
        })
        |> task.try_await_all(800_000)
        |> result.all
        |> result.map(fn(results) {
          list.any(results, fn(result) { result == True })
        })

      #(can_make_total, total)
    })
  })
  |> task.try_await_all(500_000)
  |> list.filter_map(fn(result) {
    let assert Ok(#(can_make_total, total)) = result

    case can_make_total {
      True -> Ok(total)
      False -> Error("Cant make total")
    }
  })
  |> int.sum
}

fn string_combine(a: Int, b: Int) -> Int {
  result.unwrap(int.base_parse(int.to_string(a) <> int.to_string(b), 10), 0)
}

fn apply_equation(
  total: Int,
  operands: List(Int),
  operators: List(fn(Int, Int) -> Int),
) -> Int {
  case operands {
    [] -> total
    [operand] -> {
      let assert Ok(operator) = list.first(operators)
      operator(total, operand)
    }
    [operand, ..rest] -> {
      let assert [operator, ..remaining_operators] = operators

      apply_equation(operator(total, operand), rest, remaining_operators)
    }
  }
}

fn parse_input(input_path: String) -> Result(List(#(Int, List(Int))), String) {
  simplifile.read(input_path)
  |> result.replace_error("Failed to read file")
  |> result.map(fn(file_data) {
    string.split(file_data, "\n")
    |> list.map(fn(line) {
      case string.split_once(line, ": ") {
        Error(_) -> Error("Failed to parse line")
        Ok(#(stringified_total, stringified_operands)) -> {
          let total =
            stringified_total
            |> int.base_parse(10)
            |> result.replace_error("Failed to parse total")

          let operands =
            stringified_operands
            |> string.split(" ")
            |> list.map(fn(operand) {
              operand
              |> int.base_parse(10)
              |> result.replace_error("Failed to parse operand")
            })
            |> result.all

          use total <- result.try(total)
          use operands <- result.try(operands)

          Ok(#(total, operands))
        }
      }
    })
    |> result.all
  })
  |> result.flatten
}
