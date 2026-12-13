#include "Utils.hpp"
#include <hardware/gpio.h>
#include <pico/binary_info/code.h>
#include <pico/stdio.h>
#include <pico/stdlib.h>

// data_map[bit] = pin
const int DATA_MAP[8] = {16, 17, 18, 19, 20, 21, 22, 26};

// addr_map[bit] = pin
const int ADDR_MAP[16] = {15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0};

const int CLK_PIN = 27;
const int HALT_PIN = 28;

bool clock_state = false;
int message_count = 0;

void setClock(bool on) {
  // clock signal gets inverted
  gpio_put(CLK_PIN, !on);
  clock_state = on;
}

void toggleClock() { setClock(!clock_state); }

void init() {
  gpio_init(CLK_PIN);
  gpio_set_dir(CLK_PIN, OUTPUT);
  setClock(false);

  gpio_init(HALT_PIN);
  gpio_set_dir(HALT_PIN, INPUT);

  for (uint i = 0; i < sizeof(DATA_MAP) / sizeof(DATA_MAP[0]); i++) {
    gpio_init(DATA_MAP[i]);
    gpio_set_dir(DATA_MAP[i], INPUT);
  }

  for (uint i = 0; i < sizeof(ADDR_MAP) / sizeof(ADDR_MAP[0]); i++) {
    gpio_init(ADDR_MAP[i]);
    gpio_set_dir(ADDR_MAP[i], INPUT);
  }
}

uint16_t read_addr() {
  uint16_t res = 0;

  for (uint i = 0; i < sizeof(ADDR_MAP) / sizeof(ADDR_MAP[0]); i++) {
    res |= gpio_get(ADDR_MAP[i]) << i;
  }
  return res;
}

uint8_t read_bus() {
  uint8_t res = 0;

  for (uint i = 0; i < sizeof(DATA_MAP) / sizeof(DATA_MAP[0]); i++) {
    res |= gpio_get(DATA_MAP[i]) << i;
  }

  return res;
}

bool get_halt() { return !gpio_get(HALT_PIN); }

// performs a whole clock cycle to make global clock do a half clock
void processClockCycle() {
  // should be able to wait for 500 ns and values should be updated
  toggleClock();
  sleep_ns_500();
  toggleClock();
  sleep_ns_500();

  uint16_t addr = read_addr();
  uint8_t bus = read_bus();
  bool halt = get_halt();

  printf("[%d,%d,%d,%d,%d]\r\n", message_count, clock_state, addr, bus, halt);
  message_count++;
}

int main() {
  bi_decl(bi_program_description("Breadboard Inspector"));

  init();

  // setup led pin
  gpio_init(LED_PIN);
  gpio_set_dir(LED_PIN, OUTPUT);
  gpio_put(LED_PIN, HIGH);

  stdio_init_all();
  stdio_set_translate_crlf(&stdio_usb, false);

  while (true) {
    // sleep until usb is available
    while (!stdio_usb_connected())
      sleep_ms(100);

    while (true) {
      // while not doing any operation have led pin high
      gpio_put(LED_PIN, HIGH);

      printf("Enter command: ");
      stdio_flush();
      const char *line = readLine();

      if (line[0] == 'C') {
        // since this is raw clock input, double to match sim behavior
        processClockCycle();
      } else if (line[0] == 'R') {
        // toggle until any user input
        while (true) {
          int read_char = stdio_getchar_timeout_us(100);
          if (read_char != PICO_ERROR_TIMEOUT)
            // character read, break
            break;

          processClockCycle();
        }
      } else if (line[0] == 'I') {
        // reset count
        message_count = 0;
      }
    }
  }
}
