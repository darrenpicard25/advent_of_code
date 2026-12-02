import gleam/deque
import gleam/int
import gleam/io
import gleam/list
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

  io.print("Done")
}

pub fn run_part_1(input_file_path: String) -> Result(String, String) {
  use data <- result.map(parse_input(input_file_path))

  let unoptimized_file_block =
    list.sized_chunk(data, 2)
    |> list.index_map(fn(blocks, file_id) {
      io.debug(blocks)

      case blocks {
        [file_length, free_space_length] -> {
          [
            [list.repeat(int.to_string(file_id), file_length)],
            [list.repeat(".", free_space_length)],
          ]
          |> list.flatten
        }
        [file_length] -> [list.repeat(int.to_string(file_id), file_length)]
        _ -> panic
      }
      |> list.flatten
    })
    |> list.flatten
    |> deque.from_list

  todo
}

pub fn run_part_2(input_file_path: String) -> Result(String, String) {
  todo
}

fn parse_input(input_file_path: String) -> Result(List(Int), String) {
  use data <- result.try(result.replace_error(
    simplifile.read(input_file_path),
    "Failed to read file",
  ))

  data
  |> string.split("")
  |> list.map(int.base_parse(_, 10))
  |> result.all
  |> result.replace_error("Failed to parse input")
}
