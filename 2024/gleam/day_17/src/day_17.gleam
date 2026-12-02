import gleam/float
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
  use data <- result.try(parse_input(input_file_path))

  io.debug(data)

  let #(_, output) =
    list.window_by_2(data.3)
    |> list.fold(#(#(data.0, data.1, data.2), []), fn(acc, instruction) {
      let #(opcode, literal_operand) = instruction
      let #(registries, output) = acc

      let combo_operand = case literal_operand {
        0 | 1 | 2 | 3 -> literal_operand
        4 -> registries.0
        5 -> registries.1
        6 -> registries.2
        _ -> panic
      }

      case opcode {
        0 -> {
          let result =
            float.truncate(
              int.to_float(registries.0)
              /. result.unwrap(int.power(2, int.to_float(combo_operand)), 0.0),
            )

          #(#(result, registries.1, registries.2), output)
        }
        1 -> {
          let result = int.bitwise_exclusive_or(registries.1, literal_operand)

          #(#(registries.0, result, registries.2), output)
        }
        2 -> {
          let result = combo_operand % 8

          #(#(registries.0, result, registries.2), output)
        }
        3 if registries.0 == 0 -> #(registries, output)
        3 -> {
          todo
        }
        4 -> {
          let result = int.bitwise_exclusive_or(registries.1, registries.2)

          #(#(registries.0, result, registries.2), output)
        }
        5 -> #(registries, list.prepend(output, combo_operand % 8))
        6 -> {
          let result =
            float.truncate(
              int.to_float(registries.0)
              /. result.unwrap(int.power(2, int.to_float(combo_operand)), 0.0),
            )

          #(#(registries.0, result, registries.2), output)
        }
        7 -> {
          let result =
            float.truncate(
              int.to_float(registries.0)
              /. result.unwrap(int.power(2, int.to_float(combo_operand)), 0.0),
            )

          #(#(registries.0, registries.1, result), output)
        }
        _ -> panic
      }
    })
  Ok(
    list.reverse(output)
    |> list.map(fn(x) { int.to_string(x) })
    |> string.join(""),
  )
}

pub fn run_part_2(_input_file_path: String) -> Result(String, String) {
  Error("Not implemented")
}

fn parse_input(
  input_file_path: String,
) -> Result(#(Int, Int, Int, List(Int)), String) {
  use data <- result.try(result.replace_error(
    simplifile.read(input_file_path),
    "Failed to read file",
  ))

  let lines = string.split(data, "\n")

  let assert [
    first_register_line,
    second_register_line,
    third_register_line,
    _,
    program_line,
  ] = lines

  use registry_one <- result.try(parse_registry(first_register_line))
  use registry_two <- result.try(parse_registry(second_register_line))
  use registry_three <- result.try(parse_registry(third_register_line))
  use instructions <- result.try(parse_instructions(program_line))

  Ok(#(registry_one, registry_two, registry_three, instructions))
}

fn parse_instructions(line: String) -> Result(List(Int), String) {
  let parts = string.split(line, ":")

  let assert [_, value] = parts

  string.split(value, ",")
  |> list.map(fn(x) { int.base_parse(string.trim(x), 10) })
  |> result.all
  |> result.replace_error("Failed to parse instructions")
}

fn parse_registry(line: String) -> Result(Int, String) {
  let parts = string.split(line, ":")

  let assert [_, value] = parts

  result.replace_error(
    int.base_parse(string.trim(value), 10),
    "Failed to parse registry",
  )
}
