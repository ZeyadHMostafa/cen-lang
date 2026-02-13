/**
 * @file A unified description language
 * @author  
 * @license MIT
 */

/// <reference types="tree-sitter-cli/dsl" />
// @ts-check

export default grammar({
  name: 'cendl',

  // Use extras for things that can appear literally anywhere (whitespace/comments)
  extras: $ => [],

  inline: $=> [$.element, $.value, $.content, $.sep],

  externals: $ => [
    $._data_start_name,
    $._data_content,
    $._data_end_name,
  ],


  rules: {
    
    source_file: $ => $.content,
    _ignored: $ => choice(
      $.line_comment,
      $.long_comment,
      /\s/,
      /\r/,
      /\n/
    ),
    sep: $ => seq(repeat1($._ignored),optional(seq(',',repeat($._ignored)))),

    content: $ => seq(
      optional($.sep),
      $.entry,
      repeat(seq($.sep,$.entry)),
      optional($.sep)
    ),

    entry: $ => seq(
      optional(seq(field("key",$.name), ':',optional($.sep))),
      field("value",$.element)
    ),

    element: $ => choice(
      $.value,
      $.group,
      $.tag
    ),

    group: $ => seq(
      '(',
      optional($.content,),
      ')'
    ),

    tag: $ => choice($.simple_tag, $.short_tag, $.anon_tag),

    anon_tag:$ => seq(
      '[',
      $.group,
      ']'
    ),

    simple_tag: $ => seq(
      '[',
      field("tag_name",$.name),
      optional(choice(
        seq(
          optional($.sep),
          field("content",choice($.value,$.tag)),
          optional($.sep),
          field("tag_end",$.name),
        ),
        seq(
          $.group,
          field("tag_end",$.name),
        ),
      )),
      ']'
    ),

    short_tag: $ => seq('[!', field("tag_name",$.name), $.group, '!]'),

    value: $ => choice($.number, $.name, $.string),

    name: $ => /[a-zA-Z][a-zA-Z0-9_]*/,

    number: $ => /\d[\d\.]*/,

    string: $ => choice($.literal, $.block, $.data),

    literal: $ => /"[^"]*"/,

    // [? ... ?]
    long_comment: $ => seq('[?', /([^\?]|(\?[^\]]))*/, '?]'),

    // [?] ... \n
    line_comment: $ => seq('[?]', /[^\n]*/),

    // [" ... "]
    block: $ => seq('["', /([^\"]|(\"[^\]]))*/, '"]'),

    // The trickiest bit: [name" ... "name]
    // This often requires the external scanner for 'matching' the names
    // data: $ => seq('[', $.name, '"', /[^"]*/, '"', $.name, ']'),
    data: $ => seq(
      '[',
      field('tag_type', alias($._data_start_name, $.data_tag)),
      '"',
      field('data_content', alias($._data_content, $.data_content)),
      '"',
      field('tag_end', alias($._data_end_name, $.data_tag)),
      ']'
    ),
  }
});
