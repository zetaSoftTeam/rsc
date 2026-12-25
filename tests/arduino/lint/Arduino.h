// What the test program uses of the Arduino core, declared and no more: the gate's linter reads the
// program with it (scripts/verify.sh), with no Arduino tool installed. The program itself is built with
// the real one. A function missing here fails the check: declare it as the core does.
#pragma once

using byte = unsigned char;
using size_t = decltype(sizeof(0));

// Text kept in flash, which a pointer to memory must not be taken for.
class __FlashStringHelper;
#define PROGMEM
#define PSTR(text) (text)
#define F(text) (reinterpret_cast<const __FlashStringHelper *>(PSTR(text)))
#define pgm_read_ptr(address) (*reinterpret_cast<const void *const *>(address))

extern "C" {
unsigned long millis();
double sin(double);
double cos(double);
size_t strlen(const char *);
size_t strlcpy(char *, const char *, size_t);
char *strcpy_P(char *, const char *);
int strcmp_P(const char *, const char *);
}

struct SerialPort {
    void begin(unsigned long);
    int available();
    int read();
    size_t write(int);
    size_t print(const __FlashStringHelper *);
    size_t print(const char *);
    size_t print(char);
    size_t print(byte);
    size_t print(int);
    size_t print(unsigned long);
    size_t print(double, int);
    explicit operator bool();
};
extern SerialPort Serial;
