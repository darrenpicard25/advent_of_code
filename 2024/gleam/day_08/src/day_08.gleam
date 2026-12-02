import gleam/dict.{type Dict}
import gleam/int
import gleam/io
import gleam/list
import gleam/option
import gleam/result
import gleam/string
import simplifile

type Item {
  Antenna(String)
  Antinode
}

type Position =
  #(Int, Int)

type Grid =
  Dict(Position, List(Item))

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

pub fn run_part_1(input_path: String) -> Result(String, String) {
  use grid <- result.map(parse_input(input_path))

  let updated_dict =
    dict.fold(grid, grid, fn(acc, position, position_content) {
      case list.last(position_content) {
        Ok(Antenna(frequency)) -> {
          let matching_frequency_locations =
            dict.filter(acc, fn(p, position_content) {
              case p == position, list.last(position_content) {
                True, _ -> False
                False, Ok(Antenna(f)) if f == frequency -> True
                False, _ -> False
              }
            })
            |> dict.keys

          list.fold(
            matching_frequency_locations,
            acc,
            fn(acc, matching_position) {
              let #(one, two) =
                calculate_new_antinode_positions(#(position, matching_position))

              let updated_acc = case dict.has_key(acc, one) {
                False -> acc
                True -> {
                  dict.upsert(acc, one, fn(value_at_position) {
                    case value_at_position {
                      option.Some(value) -> list.prepend(value, Antinode)
                      option.None -> [Antinode]
                    }
                  })
                }
              }

              case dict.has_key(updated_acc, two) {
                False -> updated_acc
                True -> {
                  dict.upsert(updated_acc, two, fn(value_at_position) {
                    case value_at_position {
                      option.Some(value) -> list.prepend(value, Antinode)
                      option.None -> [Antinode]
                    }
                  })
                }
              }
            },
          )
        }
        _ -> acc
      }
    })

  dict.filter(updated_dict, fn(_, position_content) {
    list.contains(position_content, Antinode)
  })
  |> dict.size
  |> int.to_string
}

pub fn run_part_2(input_path: String) -> Result(String, String) {
  use grid <- result.map(parse_input(input_path))

  let updated_dict =
    dict.fold(grid, grid, fn(acc, position, position_content) {
      case list.last(position_content) {
        Ok(Antenna(frequency)) -> {
          let matching_frequency_locations =
            dict.filter(acc, fn(p, position_content) {
              case p == position, list.last(position_content) {
                True, _ -> False
                False, Ok(Antenna(f)) if f == frequency -> True
                False, _ -> False
              }
            })
            |> dict.keys

          list.fold(
            matching_frequency_locations,
            acc,
            fn(acc, matching_position) {
              let possible_antinode_positions =
                calculate_multiple_new_antinode_positions(#(
                  position,
                  matching_position,
                ))

              list.fold(
                possible_antinode_positions,
                acc,
                fn(acc, antinode_position) {
                  case dict.has_key(acc, antinode_position) {
                    False -> acc
                    True -> {
                      dict.upsert(acc, antinode_position, fn(value_at_position) {
                        case value_at_position {
                          option.Some(value) -> list.prepend(value, Antinode)
                          option.None -> [Antinode]
                        }
                      })
                    }
                  }
                },
              )
            },
          )
        }
        _ -> acc
      }
    })

  dict.filter(updated_dict, fn(_, position_content) {
    list.contains(position_content, Antinode)
  })
  |> dict.size
  |> int.to_string
}

pub fn calculate_new_antinode_positions(
  positions: #(Position, Position),
) -> #(Position, Position) {
  let dx = positions.1.0 - positions.0.0
  let dy = positions.1.1 - positions.0.1

  #(#(positions.0.0 - dx, positions.0.1 - dy), #(
    positions.1.0 + dx,
    positions.1.1 + dy,
  ))
}

pub fn calculate_multiple_new_antinode_positions(
  positions: #(Position, Position),
) -> List(Position) {
  let dx = positions.1.0 - positions.0.0
  let dy = positions.1.1 - positions.0.1

  list.range(0, 100)
  |> list.map(fn(i) {
    [
      #(positions.0.0 - { dx * i }, positions.0.1 - { dy * i }),
      #(positions.1.0 + { dx * i }, positions.1.1 + { dy * i }),
    ]
  })
  |> list.flatten
}

fn parse_input(input_path: String) -> Result(Grid, String) {
  use file_content <- result.map(result.replace_error(
    simplifile.read(input_path),
    "Failed to read input file",
  ))

  string.split(file_content, "\n")
  |> list.index_map(fn(line, row) {
    string.split(line, "")
    |> list.index_map(fn(char, col) {
      case char {
        "." -> #(#(col, row), [])
        c -> #(#(col, row), [Antenna(c)])
      }
    })
  })
  |> list.flatten
  |> dict.from_list
}
