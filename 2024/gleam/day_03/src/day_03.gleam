import gleam/int
import gleam/io
import gleam/list
import gleam/option
import gleam/regexp
import gleam/result
import gleam/string
import simplifile

pub fn main() {
  run_part_1("./data/input.txt")
  |> result.unwrap("Failed")
  |> string.append(to: "Part 1: ")
  |> io.println

  run_part_2("./data/input.txt")
  |> result.unwrap("Failed")
  |> string.append(to: "Part 2: ")
  |> io.println
}

fn get_data(file: String) -> Result(String, Nil) {
  simplifile.read(file)
  |> result.replace_error(Nil)
}

pub fn run_part_1(input_path: String) -> Result(String, Nil) {
  let assert Ok(data) = get_data(input_path)

  let assert Ok(re) =
    regexp.compile(
      "mul\\((\\d+),(\\d+)\\)",
      regexp.Options(case_insensitive: True, multi_line: True),
    )

  Ok(
    regexp.scan(re, data)
    |> list.fold(0, fn(sum, match) {
      match.submatches
      |> option.all
      |> option.map(fn(submatches) {
        submatches
        |> list.map(int.base_parse(_, 10))
        |> result.all
      })
      |> option.to_result(Nil)
      |> result.flatten
      |> result.map(int.product)
      |> result.unwrap(0)
      |> int.add(sum)
    })
    |> int.to_string,
  )
}

type Symbol {
  Mul(Int, Int)
  Do
  Dont
}

pub fn run_part_2(input_path: String) -> Result(String, Nil) {
  let assert Ok(data) = get_data(input_path)

  let assert Ok(re) =
    regexp.compile(
      "(mul\\(\\d+,\\d+\\))|do\\(\\)|don't\\(\\)",
      regexp.Options(case_insensitive: True, multi_line: True),
    )

  regexp.scan(re, data)
  |> list.map(fn(match) {
    case match.content {
      "mul(" <> rest -> {
        let assert [num1, num2] = string.split(string.drop_end(rest, 1), ",")
        let num1_result =
          int.base_parse(num1, 10)
          |> result.replace_error(Nil)

        use num1 <- result.map(num1_result)

        let num2_result =
          int.base_parse(num2, 10)
          |> result.replace_error(Nil)

        use num2 <- result.map(num2_result)

        Ok(Mul(num1, num2))
      }
      "do()" -> Ok(Do)
      "don't()" -> Ok(Dont)
      _ -> Error(Nil)
    }
  })
  |> result.all
  |> result.map(list.fold(
    over: _,
    from: #(0, True),
    with: fn(result, symbol) {
      let #(sum, should_do) = result
      case symbol {
        Mul(_, _) if !should_do -> result
        Mul(num1, num2) -> #(int.add(num1 * num2, sum), True)
        Do -> #(sum, True)
        Dont -> #(sum, False)
      }
    },
  ))
  |> result.map(fn(result) { result.0 })
  |> result.map(int.to_string)
}
