#pragma once

#include <cctype>
#include <cstdint>
#include <cstdio>
#include <pico.h>
#include <pico/stdio.h>

using byte = uint8_t;
using word = uint16_t;

#define LOW 0u
#define HIGH 1u

#define INPUT 0u
#define OUTPUT 1u

static const uint LED_PIN = 25;

// sleeps for at least 200 ns (assuming 125Mhz clock - 8 ns per clock cycle)
void sleep_ns_200();

// sleeps for at least 500 ns (assuming 125Mhz clock - 8 ns per clock cycle)
void sleep_ns_500();

// Read a line of data from the serial connection.
// returns pointer to buffer
const char *readLine();

/**
 * CLI parse functions
 */
const char hexMap[] = "0123456789abcdef";
const uint32_t unspec = ~0;
uint32_t if_unspec(uint32_t val, uint32_t repl);

/************************************************************
 * convert a single hex character [0-9a-fA-F] to its value
 * @param char c single character (digit)
 * @return byte value of the digit (0-15)
 ************************************************************/
byte hexDigit(char c);

/************************************************************
 * Convert a hex string to a uint32_t value.
 * Skips leading spaces and terminates on the first non-hex
 * character.  Leading zeroes are not required.
 *
 * No error checking is performed - if no hex is found then
 * defaultValue is returned.  Similarly, a hex string of more than
 * 8 digits will return the value of the last 8 digits.
 * @param pointer to string with the hex value of the word (modified)
 * @return unsigned int represented by the digits
 ************************************************************/
uint32_t getHex32(const char *&pData, uint32_t defaultValue = unspec);

void printByte(byte b);

void printWord(word w);

/*
 * Prints a 32 bit value as a hex.
 *
 * Note that no values over 5 digits are used in
 * this appication, so only 5 digits are printed.*/
void printHex32(uint32_t u32);

// If the user presses a key then pause until they press another.  Return true
// if Ctrl-C is pressed.
bool checkForBreak();
