import gleam/dict
import gleam/int
import gleam/io
import gleam/list
import gleam/result
import gleam/set
import gleam/string
import simplifile

type Direction {
  North
  East
  South
  West
}

type Person {
  Guard(position: Position, direction: Direction)
}

type Position =
  #(Int, Int)

type Map =
  dict.Dict(Position, Item)

type Item {
  EmptySpace
  Wall
}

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
  use #(map, guard) <- result.map(parse_input(input_path))

  run_simulation(map, guard, set.new())
  |> result.unwrap(0)
  |> int.to_string
}

pub fn run_part_2(input_path: String) -> Result(String, String) {
  use #(map, guard) <- result.map(parse_input(input_path))

  dict.filter(map, fn(position, _) {
    let new_map = dict.insert(map, position, Wall)

    case run_simulation(new_map, guard, set.new()) {
      Ok(_) -> False
      Error(_) -> True
    }
  })
  |> dict.size
  |> int.to_string
}

fn run_simulation(
  map: Map,
  guard: Person,
  history: set.Set(Person),
) -> Result(Int, Nil) {
  let new_guard = advance(guard)
  let already_visited = set.contains(history, new_guard)

  case already_visited, dict.get(map, new_guard.position) {
    True, _ -> Error(Nil)
    _, Ok(EmptySpace) ->
      run_simulation(map, new_guard, set.insert(history, new_guard))
    _, Ok(Wall) ->
      run_simulation(
        map,
        Guard(guard.position, rotate_direction(guard.direction)),
        history,
      )
    _, _ -> Ok(set.size(history))
  }
}

fn rotate_direction(direction: Direction) -> Direction {
  case direction {
    North -> East
    East -> South
    South -> West
    West -> North
  }
}

fn advance(guard: Person) -> Person {
  let Guard(position, direction) = guard

  case direction {
    East -> Guard(#(position.0 + 1, position.1), direction)
    North -> Guard(#(position.0, position.1 - 1), direction)
    South -> Guard(#(position.0, position.1 + 1), direction)
    West -> Guard(#(position.0 - 1, position.1), direction)
  }
}

fn parse_input(input_path: String) -> Result(#(Map, Person), String) {
  simplifile.read(input_path)
  |> result.replace_error("Unable to read file")
  |> result.map(fn(file_content) {
    let map = parse_map(file_content)
    let person = parse_person(file_content)

    #(map, person)
  })
}

fn parse_person(file_content: String) -> Person {
  string.split(file_content, "\n")
  |> list.index_fold(
    Guard(#(0, 0), North),
    fn(guard_position, line, row_number) {
      string.split(line, "")
      |> list.index_fold(
        guard_position,
        fn(guard_position, char, column_number) {
          case char {
            "^" -> Guard(#(column_number, row_number), North)
            ">" -> Guard(#(column_number, row_number), East)
            "v" -> Guard(#(column_number, row_number), South)
            "<" -> Guard(#(column_number, row_number), West)
            _ -> guard_position
          }
        },
      )
    },
  )
}

fn parse_map(raw_map: String) -> Map {
  string.split(raw_map, "\n")
  |> list.index_map(fn(line, row_number) {
    string.split(line, "")
    |> list.index_map(fn(char, column_number) {
      case char {
        "." -> #(#(column_number, row_number), EmptySpace)
        "#" -> #(#(column_number, row_number), Wall)
        _ -> #(#(column_number, row_number), EmptySpace)
      }
    })
  })
  |> list.flatten
  |> dict.from_list
}
