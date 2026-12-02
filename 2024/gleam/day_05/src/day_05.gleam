import gleam/int
import gleam/io
import gleam/list
import gleam/order
import gleam/result
import gleam/string
import simplifile

type OrderRule =
  #(Int, Int)

type Page =
  List(Int)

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
  let file_results =
    simplifile.read(input_path)
    |> result.replace_error("Unable to read file")
    |> result.try(parse_input)

  use #(order_rules, pages) <- result.try(file_results)

  Ok(
    pages
    |> list.filter(fn(page) {
      list.all(order_rules, page_follows_rule(page, _))
    })
    |> list.map(fn(page) {
      let length = list.length(page)

      let #(_, items) = list.split(page, length / 2)

      result.unwrap(list.first(items), 0)
    })
    |> int.sum
    |> int.to_string,
  )
}

pub fn run_part_2(input_path: String) -> Result(String, String) {
  let file_results =
    simplifile.read(input_path)
    |> result.replace_error("Unable to read file")
    |> result.try(parse_input)

  use #(order_rules, pages) <- result.try(file_results)

  Ok(
    pages
    |> list.filter(fn(page) {
      list.any(order_rules, fn(rule) { !page_follows_rule(page, rule) })
    })
    |> list.map(fn(page) {
      let length = list.length(page)

      let results = list.sort(page, get_comparer(order_rules))

      let #(_, items) = list.split(results, length / 2)

      result.unwrap(list.first(items), 0)
    })
    |> int.sum
    |> int.to_string,
  )
}

fn get_comparer(rule: List(OrderRule)) -> fn(Int, Int) -> order.Order {
  fn(a, b) {
    case list.contains(rule, #(a, b)), list.contains(rule, #(b, a)) {
      True, _ -> order.Gt
      _, True -> order.Lt
      _, _ -> order.Eq
    }
  }
}

fn page_follows_rule(page: Page, rule: OrderRule) -> Bool {
  case list.contains(page, rule.0) && list.contains(page, rule.1) {
    True -> {
      let #(_, remaining_page) =
        list.split_while(page, fn(item) { item != rule.0 })

      list.contains(remaining_page, rule.1)
    }
    False -> True
  }
}

fn parse_input(input: String) -> Result(#(List(OrderRule), List(Page)), String) {
  case string.split(input, "\n\n") {
    [order_rules_data, pages_data] -> {
      parse_pages(pages_data)
      |> result.try(fn(pages) {
        parse_order_rules(order_rules_data)
        |> result.map(fn(order_rules) { #(order_rules, pages) })
      })
    }
    _ -> Error("Unable to extract pages and order rules")
  }
}

fn parse_pages(input: String) -> Result(List(Page), String) {
  input
  |> string.split("\n")
  |> list.map(fn(line) {
    string.split(line, ",")
    |> list.map(fn(item) {
      int.base_parse(item, 10)
      |> result.replace_error("Unable to parse item")
    })
    |> result.all
  })
  |> result.all
}

fn parse_order_rules(input: String) -> Result(List(OrderRule), String) {
  input
  |> string.split("\n")
  |> list.map(fn(line) {
    case string.split(line, "|") {
      [part1, part2] -> {
        int.base_parse(part1, 10)
        |> result.replace_error("Unable to parse part1")
        |> result.try(fn(part1) {
          int.base_parse(part2, 10)
          |> result.replace_error("Unable to parse part2")
          |> result.map(fn(part2) { #(part1, part2) })
        })
      }
      _ -> Error("Unable to extract order rule")
    }
  })
  |> result.all
}
