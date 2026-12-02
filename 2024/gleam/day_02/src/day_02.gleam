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
}

fn parse_file(file: String) -> Result(List(List(Int)), Nil) {
  file
  |> string.split("\n")
  |> list.map(string.split(_, " "))
  |> list.map(list.map(_, int.base_parse(_, 10)))
  |> list.map(result.all(_))
  |> result.all
}

fn is_basic_safe(report: List(Int)) -> Bool {
  let sorted_report = list.sort(report, int.compare)
  let is_ordered =
    sorted_report == report || sorted_report == list.reverse(report)

  let has_small_increments =
    list.window(report, 2)
    |> list.all(fn(group) {
      let assert [a, b] = group

      int.absolute_value(a - b) <= 3 && int.absolute_value(a - b) > 0
    })

  is_ordered && has_small_increments
}

fn is_complicated_safe(report: List(Int)) -> Bool {
  list.index_map(report, fn(_, index) {
    let #(first_half, second_half) = list.split(report, index)
    let trimmed_second_half = result.unwrap(list.rest(second_half), second_half)

    is_basic_safe(list.flatten([first_half, trimmed_second_half]))
  })
  |> list.any(fn(x) { x })
}

pub fn run_part_1(input_path: String) -> Result(String, Nil) {
  // Attempt 1
  simplifile.read(input_path)
  |> result.replace_error(Nil)
  |> result.try(parse_file)
  |> result.map(fn(data) {
    data
    |> list.filter(is_basic_safe)
    |> list.length
    |> int.to_string
  })

  // Attmept 2
  simplifile.read(input_path)
  |> result.replace_error(Nil)
  |> result.try(parse_file)
  |> result.map(list.filter(_, is_basic_safe))
  |> result.map(list.length)
  |> result.map(int.to_string)

  // Attempt 3
  let content =
    simplifile.read(input_path)
    |> result.replace_error(Nil)
    |> result.try(parse_file)

  use x <- result.map(content)

  x
  |> list.filter(is_basic_safe)
  |> list.length
  |> int.to_string
}

pub fn run_part_2(input_path: String) -> Result(String, Nil) {
  simplifile.read(input_path)
  |> result.replace_error(Nil)
  |> result.try(parse_file)
  |> result.map(fn(data) {
    data
    |> list.filter(is_complicated_safe)
    |> list.length
    |> int.to_string
  })
}
