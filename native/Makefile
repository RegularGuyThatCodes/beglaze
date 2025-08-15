CC=gcc
CFLAGS=-Wall -Wextra -O2 -shared -fPIC
LDFLAGS=-luser32 -lgdi32 -ldwmapi -lshell32
TARGET=win32_bridge.dll
SOURCE=win32_bridge.c

all: $(TARGET)

$(TARGET): $(SOURCE)
	$(CC) $(CFLAGS) -o $(TARGET) $(SOURCE) $(LDFLAGS)

clean:
	del $(TARGET)

.PHONY: all clean
