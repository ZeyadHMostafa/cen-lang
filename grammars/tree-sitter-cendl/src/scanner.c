#include <tree_sitter/parser.h>
#include <string.h>
#include <wctype.h>

enum TokenType {
  DATA_START_NAME,
  DATA_CONTENT,
  DATA_END_NAME
};

// This struct is our 'payload' (state)
typedef struct {
  char delimiter[256];
  uint32_t delimiter_len;
} Scanner;

void *tree_sitter_cendl_external_scanner_create() {
  return calloc(1, sizeof(Scanner));
}

void tree_sitter_cendl_external_scanner_destroy(void *payload) {
  free(payload);
}

// Crucial: This saves the state so Tree-sitter can backtrack
unsigned tree_sitter_cendl_external_scanner_serialize(void *payload, char *buffer) {
  Scanner *s = (Scanner *)payload;
  memcpy(buffer, s->delimiter, s->delimiter_len);
  return s->delimiter_len;
}

void tree_sitter_cendl_external_scanner_deserialize(void *payload, const char *buffer, unsigned length) {
  Scanner *s = (Scanner *)payload;
  s->delimiter_len = length;
  if (length > 0) {
    memcpy(s->delimiter, buffer, length);
  }
}

bool tree_sitter_cendl_external_scanner_scan(void *payload, TSLexer *lexer, const bool *valid_symbols) {
  Scanner *s = (Scanner *)payload;

  // 1. Capture the start name
  if (valid_symbols[DATA_START_NAME]) {
    // Skip whitespace
    while (iswspace(lexer->lookahead)) lexer->advance(lexer, true);

    // 1. Peek/Collect the name, but don't 'accept' it yet
    s->delimiter_len = 0;
    while (iswalnum(lexer->lookahead) || lexer->lookahead == '_') {
        s->delimiter[s->delimiter_len++] = lexer->lookahead;
        lexer->advance(lexer, false);
    }

    // 2. THE CRITICAL CHECK: Is the very next char a quote?
    if (lexer->lookahead == '"') {
        lexer->result_symbol = DATA_START_NAME;
        return true; // Only now do we claim this is a DATA_START_NAME
    }

    // If no quote, we return false so the regular 'name' rule can try
    return false;
  }

  // 2. The Greedy Content
  if (valid_symbols[DATA_CONTENT]) {
    lexer->result_symbol = DATA_CONTENT;
    while (lexer->lookahead != 0) {
      if (lexer->lookahead == '"') {
        // Peek ahead to see if the closing tag matches
        lexer->mark_end(lexer); // Found a potential end
        lexer->advance(lexer, false);
        
        bool match = true;
        for (uint32_t i = 0; i < s->delimiter_len; i++) {
          if (lexer->lookahead != s->delimiter[i]) {
            match = false;
            break;
          }
          lexer->advance(lexer, false);
        }
        
        if (match && lexer->lookahead == ']') {
          return true; // We stop BEFORE the "name]
        }
      }
      lexer->advance(lexer, false);
    }
  }

  // 3. Match the end name (simply consume it as it's already verified)
  if (valid_symbols[DATA_END_NAME]) {
    for (uint32_t i = 0; i < s->delimiter_len; i++) {
      if (lexer->lookahead != s->delimiter[i]) return false;
      lexer->advance(lexer, false);
    }
    lexer->result_symbol = DATA_END_NAME;
    return true;
  }

  return false;
}