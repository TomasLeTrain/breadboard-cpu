#include "Utils.hpp"

void sleep_ns_200() { busy_wait_at_least_cycles(200 / 8); }
void sleep_ns_500() { busy_wait_at_least_cycles(500 / 8); }

// Read a line of data from the serial connection.
// returns pointer to buffer
const char *readLine() {
  static const size_t len = 120;
  static char buffer[120];

  for (int ix = 0; (ix < len); ix++) {
    buffer[ix] = 0;
  }

  // read serial data until linebreak or buffer is full
  char c = ' ';
  int ix = 0;
  do {
    if (int read_char = getchar(); read_char != PICO_ERROR_TIMEOUT) {
      c = read_char;
      // backspace character
      if (c == '\b' || c == 0x7f) {
        if (ix > 0) {
          --ix;
          // print sequence to visually erase character
          printf("\b \b");
        }
      } else if ((c == '\n') || (c == '\r')) {
        // ensure both get sent regardless of which one gets received
        printf("\r\n");
        buffer[ix++] = c;
      } else {
        if (ix < len - 1) {
          // normal character
          buffer[ix++] = c;
          putchar(c);
        }
      }
    }
  } while ((c != '\n') && (c != '\r'));

  buffer[ix - 1] = 0;
  return buffer;
}

uint32_t if_unspec(uint32_t val, uint32_t repl) {
  return val == unspec ? repl : val;
}

byte hexDigit(char c) {
  if ((c >= '0') && (c <= '9')) {
    return c - '0';
  } else if ((c >= 'a') && (c <= 'f')) {
    return c - 'a' + 10;
  } else if ((c >= 'A') && (c <= 'F')) {
    return c - 'A' + 10;
  } else {
    return 0xff;
  }
}

uint32_t getHex32(const char *&pData, uint32_t defaultValue) {
  uint32_t u32 = 0;

  while (isspace(*pData)) {
    ++pData;
  }

  if (isxdigit(*pData)) {
    while (isxdigit(*pData)) {
      u32 = (u32 << 4) | hexDigit(*pData++);
    }
  } else {
    u32 = defaultValue;
  }

  return u32;
}

void printByte(byte b) {
  char line[3];

  line[0] = hexMap[b >> 4];
  line[1] = hexMap[b & 0x0f];
  line[2] = '\0';

  printf("%s", line);
}

void printWord(word w) {
  char line[5];

  line[0] = hexMap[(w >> 12) & 0x0f];
  line[1] = hexMap[(w >> 8) & 0x0f];
  line[2] = hexMap[(w >> 4) & 0x0f];
  line[3] = hexMap[(w) & 0x0f];
  line[4] = '\0';

  printf("%s", line);
}

void printHex32(uint32_t u32) {
  char line[6];

  line[0] = hexMap[(u32 >> 16) & 0x0f];
  line[1] = hexMap[(u32 >> 12) & 0x0f];
  line[2] = hexMap[(u32 >> 8) & 0x0f];
  line[3] = hexMap[(u32 >> 4) & 0x0f];
  line[4] = hexMap[(u32) & 0x0f];
  line[5] = '\0';

  printf("%s", line);
}

bool checkForBreak() {
  int c = stdio_getchar_timeout_us(100);
  if (c == PICO_ERROR_TIMEOUT)
    return false;
  else {
    while (c != PICO_ERROR_TIMEOUT) {
      if (c == 0x03)
        return true;
      c = stdio_getchar_timeout_us(100);
    }
  }

  return false;
}
