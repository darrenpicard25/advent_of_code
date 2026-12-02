import gleam/dict.{type Dict}
import gleam/int
import gleam/io
import gleam/list
import gleam/result
import gleam/set.{type Set}
import gleam/string
import simplifile

type Position =
  #(Int, Int)

type Plot =
  #(String, Set(Position))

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

pub fn run_part_1(file_path: String) -> Result(String, String) {
  use data <- result.map(parse_input(file_path))

  dict.fold(data, list.new(), fn(acc: List(Plot), position, plant_type) {
    let is_already_planted =
      list.any(acc, fn(plot) {
        plot.0 == plant_type && set.contains(plot.1, position)
      })

    case is_already_planted {
      True -> acc
      False -> {
        let new_plot =
          find_all_neighbors(
            position,
            plant_type,
            set.from_list([position]),
            data,
          )

        list.prepend(acc, #(plant_type, new_plot))
      }
    }
  })
  |> list.map(fn(plot) {
    let area = set.size(plot.1)
    let perimeter =
      set.to_list(plot.1)
      |> list.map(fn(position) {
        list.filter(directions, fn(direction) {
          let new_position = #(
            position.0 + direction.0,
            position.1 + direction.1,
          )
          dict.get(data, new_position) != Ok(plot.0)
        })
        |> list.length
      })
      |> int.sum

    area * perimeter
  })
  |> int.sum
  |> int.to_string
}

pub fn run_part_2(_file_path: String) -> Result(String, String) {
  use data <- result.map(parse_input(file_path))

  dict.fold(data, list.new(), fn(acc: List(Plot), position, plant_type) {
    let is_already_planted =
      list.any(acc, fn(plot) {
        plot.0 == plant_type && set.contains(plot.1, position)
      })

    case is_already_planted {
      True -> acc
      False -> {
        let new_plot =
          find_all_neighbors(
            position,
            plant_type,
            set.from_list([position]),
            data,
          )

        list.prepend(acc, #(plant_type, new_plot))
      }
    }
  })
  |> list.map(fn(plot) {
    let area = set.size(plot.1)
    let number_of_sides = number_of_sides(plot)

    area * number_of_sides
  })
  |> int.sum
  |> int.to_string
}

fn number_of_sides(plot: Plot) -> Int {
  set.to_list(plot.1)
  |> list.map(fn(position) {
    list.filter(directions, fn(direction) {
      let new_position = #(position.0 + direction.0, position.1 + direction.1)
      dict.get(data, new_position) != Ok(plot.0)
    })
    |> list.length
  })
  |> int.sum

  todo
}

fn find_all_neighbors(
  position: Position,
  plant_type: String,
  neighbors: Set(Position),
  farm: Dict(Position, String),
) -> Set(Position) {
  list.fold(directions, neighbors, fn(acc, direction) {
    let new_position = #(position.0 + direction.0, position.1 + direction.1)

    let new_value = dict.get(farm, new_position)

    case set.contains(acc, new_position), new_value == Ok(plant_type) {
      False, True -> {
        find_all_neighbors(
          new_position,
          plant_type,
          set.insert(acc, new_position),
          farm,
        )
      }
      _, _ -> acc
    }
  })
}

fn parse_input(file_path: String) -> Result(Dict(Position, String), String) {
  use raw_data <- result.map(result.replace_error(
    simplifile.read(file_path),
    "Failed to read file",
  ))

  string.split(raw_data, "\n")
  |> list.index_map(fn(line, row) {
    string.split(line, "")
    |> list.index_map(fn(char, col) { #(#(row, col), char) })
  })
  |> list.flatten
  |> dict.from_list
}
