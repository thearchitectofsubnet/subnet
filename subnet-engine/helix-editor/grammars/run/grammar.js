/**
 * Tree-sitter grammar for .run block-notation files.
 * Blocks are '<kind> start ... <kind> end' boxes (title, paragraph,
 * code, list, chapter, section, quote, table); 'key: value' lines
 * and plain text lines nest inside them.
 */
module.exports = grammar({
  name: 'run',

  extras: $ => [/[ \t]+/],

  rules: {
    source_file: $ => repeat($._node),

    _node: $ => choice($.block, $.key_value, $.text_line, $._newline),

    block: $ => seq(
      $.block_kind,
      'start',
      repeat($._node),
      $.block_kind,
      'end',
    ),

    block_kind: $ => choice(
      'title',
      'paragraph',
      'code',
      'list',
      'chapter',
      'section',
      'quote',
      'table',
    ),

    key_value: $ => seq(
      field('key', $.key),
      ':',
      field('value', $.value),
    ),

    key: $ => token(/[A-Za-z][\w-]*/),

    value: $ => token(/[^\n]*/),

    text_line: $ => token(/[^\n]+/),

    _newline: $ => token(/\r?\n/),
  },
});
