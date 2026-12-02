import gleam/dict.{type Dict}
import gleam/int
import gleam/io
import gleam/list
import gleam/result
import gleam/string
import simplifile

const surrounding_coordinates: List(#(Int, Int)) = [
  #(-1, -1), #(0, -1), #(1, -1), #(-1, 0), #(1, 0), #(-1, 1), #(0, 1), #(1, 1),
]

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

pub fn run_part_1(input_path: String) -> Result(String, String) {
  let input_result = parse_input(input_path)
  use letters <- result.map(input_result)

  dict.fold(letters, 0, fn(total_words, key, value) {
    case value {
      "X" -> {
        list.count(surrounding_coordinates, can_form_word(
          letters,
          key,
          _,
          "XMAS",
        ))
        + total_words
      }
      _ -> total_words
    }
  })
  |> int.to_string
}

pub fn run_part_2(input_path: String) -> Result(String, String) {
  let input_result = parse_input(input_path)
  use letters <- result.map(input_result)

  dict.fold(letters, 0, fn(total_words, key, value) {
    case value {
      "A" -> {
        case is_x_mas(letters, key) {
          False -> total_words
          True -> total_words + 1
        }
      }
      _ -> total_words
    }
  })
  |> int.to_string
}

fn is_x_mas(letters: Dict(#(Int, Int), String), start: #(Int, Int)) -> Bool {
  let first_cross =
    result.unwrap(dict.get(letters, #(start.0 - 1, start.1 - 1)), "")
    <> "A"
    <> result.unwrap(dict.get(letters, #(start.0 + 1, start.1 + 1)), "")

  let second_cross =
    result.unwrap(dict.get(letters, #(start.0 + 1, start.1 - 1)), "")
    <> "A"
    <> result.unwrap(dict.get(letters, #(start.0 - 1, start.1 + 1)), "")

  { first_cross == "MAS" && second_cross == "MAS" }
  || {
    string.reverse(first_cross) == "MAS"
    && string.reverse(second_cross) == "MAS"
  }
  || { first_cross == "MAS" && string.reverse(second_cross) == "MAS" }
  || { string.reverse(first_cross) == "MAS" && second_cross == "MAS" }
}

fn can_form_word(
  letters: Dict(#(Int, Int), String),
  start: #(Int, Int),
  direction: #(Int, Int),
  word: String,
) -> Bool {
  list.range(0, string.length(word) - 1)
  |> list.index_map(fn(_, index) {
    dict.get(letters, #(
      start.0 + direction.0 * index,
      start.1 + direction.1 * index,
    ))
  })
  |> list.filter_map(fn(x) { x })
  |> string.join("")
  == word
}

fn parse_input(input_path: String) -> Result(Dict(#(Int, Int), String), String) {
  simplifile.read(input_path)
  |> result.replace_error("Failed to read input file")
  |> result.map(fn(data) {
    data
    |> string.split("\n")
    |> list.index_map(fn(line, row_number) {
      line
      |> string.to_graphemes
      |> list.index_map(fn(char, column_number) {
        #(#(column_number, row_number), char)
      })
    })
    |> list.flatten
    |> dict.from_list
  })
}
