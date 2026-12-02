import gleam/dict.{type Dict}
import gleam/int
import gleam/io
import gleam/list
import gleam/result
import gleam/set
import gleam/string
import simplifile

type Position =
  #(Int, Int)

const directions: List(Position) = [#(0, 1), #(1, 0), #(0, -1), #(-1, 0)]

pub fn main() {
  run_part_1("./data/input.txt")
  |> result.unwrap("Failed")
  |> string.append(to: "Part 1: ")
  |> io.println

  run_part_2("./data/input.txt")
  |> result.unwrap("Failed")
  |> string.append(to: "Part 2: ")
  |> io.println

  io.print("Done")
}

pub fn run_part_1(input_file_path: String) -> Result(String, String) {
  use map <- result.map(parse_input(input_file_path))

  let starting_points =
    dict.filter(map, fn(_, value) { value == 0 }) |> dict.keys

  list.map(starting_points, fn(start_point) {
    case dict.get(map, start_point) {
      Ok(value) ->
        list.map(collect_paths(map, #(start_point, value)), fn(path) {
          list.prepend(path, start_point)
        })
      Error(_) -> []
    }
  })
  |> list.map(fn(starting_point_paths) {
    list.filter(starting_point_paths, fn(paths) { list.length(paths) == 10 })
    |> list.filter_map(fn(path) { list.last(path) })
    |> set.from_list
    |> set.size
  })
  |> int.sum
  |> int.to_string
}

pub fn run_part_2(input_file_path: String) -> Result(String, String) {
  use map <- result.map(parse_input(input_file_path))

  let starting_points =
    dict.filter(map, fn(_, value) { value == 0 }) |> dict.keys

  list.map(starting_points, fn(start_point) {
    case dict.get(map, start_point) {
      Ok(value) ->
        list.map(collect_paths(map, #(start_point, value)), fn(path) {
          list.prepend(path, start_point)
        })
      Error(_) -> []
    }
  })
  |> list.map(fn(starting_point_paths) {
    list.filter(starting_point_paths, fn(paths) { list.length(paths) == 10 })
    |> list.length
  })
  |> int.sum
  |> int.to_string
}

fn collect_paths(
  map: Dict(Position, Int),
  point: #(Position, Int),
) -> List(List(Position)) {
  let #(position, value) = point

  list.fold(directions, [], fn(acc, direction) {
    let new_position = #(position.0 + direction.0, position.1 + direction.1)

    case dict.get(map, new_position) {
      Ok(new_value) if new_value == value + 1 -> {
        case new_value {
          9 -> {
            list.prepend(acc, [new_position])
          }
          _ -> {
            let new_lists =
              list.map(collect_paths(map, #(new_position, new_value)), fn(path) {
                list.prepend(path, new_position)
              })

            list.append(acc, new_lists)
          }
        }
      }
      _ -> acc
    }
  })
}

fn parse_input(input_file_path: String) -> Result(Dict(Position, Int), String) {
  use data <- result.map(result.replace_error(
    simplifile.read(input_file_path),
    "Failed to read file",
  ))

  string.split(data, "\n")
  |> list.index_map(fn(line, row) {
    string.split(line, "")
    |> list.index_map(fn(char, col) {
      let value = result.unwrap(int.base_parse(char, 10), 99)

      #(#(col, row), value)
    })
  })
  |> list.flatten
  |> dict.from_list
}
