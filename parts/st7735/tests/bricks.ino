// A game of bricks by the Adafruit ST7735 and GFX libraries: a knob moves the
// paddle, and the ball takes away each brick it touches.
//
//   A0   potentiometer
//   D8   RESET of the display
//   D9   A0 of the display
//   D10  CS of the display
//   D11  SDA of the display
//   D13  SCK of the display

#include <SPI.h>
#include <Adafruit_GFX.h>
#include <Adafruit_ST7735.h>

const int KNOB = A0, CS = 10, DC = 9, RST = 8;
const int WIDTH = 128, HEIGHT = 160;
const int ROWS = 5, COLUMNS = 8, TOP = 16, TALL = 8, WIDE = WIDTH / COLUMNS;
const int FLOOR = 148, REACH = 30, BALL = 5;
const unsigned BACK = 0x0009, PADDLE = ST77XX_ORANGE;
const unsigned COLORS[ROWS] = {ST77XX_RED, 0xFC60, ST77XX_YELLOW, ST77XX_GREEN, 0x05FF};

// On the pins of the SPI bus, which goes at 8 MHz.
Adafruit_ST7735 tft(CS, DC, RST);
bool bricks[ROWS][COLUMNS];
int left;
int paddle, x = 33, y = 90, right = 1, down = 2;
unsigned long last;

void brick(int row, int column, unsigned color) {
  tft.fillRect(column * WIDE + 1, TOP + row * TALL + 1, WIDE - 2, TALL - 2, color);
}

void build() {
  for (int row = 0; row < ROWS; row++) {
    for (int column = 0; column < COLUMNS; column++) {
      bricks[row][column] = true;
      brick(row, column, COLORS[row]);
    }
  }
  left = ROWS * COLUMNS;
}

// Takes away the brick at a dot, if there is one.
bool breaks(int x, int y) {
  int row = (y - TOP) / TALL, column = x / WIDE;
  if (y < TOP || row >= ROWS || x < 0 || column >= COLUMNS) return false;
  if (!bricks[row][column]) return false;
  bricks[row][column] = false;
  brick(row, column, BACK);
  left--;
  return true;
}

void setup() {
  tft.initR(INITR_BLACKTAB);
  tft.fillScreen(BACK);
  build();
}

void loop() {
  // 50 steps a second.
  if (millis() - last < 20) return;
  last = millis();

  int to = map(analogRead(KNOB), 0, 1023, 0, WIDTH - REACH);
  if (to != paddle) {
    // What it leaves behind, and then all of it.
    if (to > paddle) tft.fillRect(paddle, FLOOR, min(to - paddle, REACH), 4, BACK);
    else tft.fillRect(max(to + REACH, paddle), FLOOR, min(paddle - to, REACH), 4, BACK);
    paddle = to;
  }
  tft.fillRect(paddle, FLOOR, REACH, 4, PADDLE);

  tft.fillRect(x, y, BALL, BALL, BACK);
  x = constrain(x + right, 0, WIDTH - BALL);
  int edge = right > 0 ? x + BALL - 1 : x;
  // Both corners are looked at: a brick it goes over is gone, whole.
  bool met = breaks(edge, y) | breaks(edge, y + BALL - 1);
  if (met || x == 0 || x == WIDTH - BALL) right = -right;

  y += down;
  edge = down > 0 ? y + BALL - 1 : y;
  met = breaks(x, edge) | breaks(x + BALL - 1, edge);
  if (met || y <= 2) {
    down = -down;
  } else if (down > 0 && edge >= FLOOR && edge < FLOOR + 4 && x + BALL > paddle &&
             x < paddle + REACH) {
    // Away from the middle of the paddle it leaves more to the side.
    int off = x + BALL / 2 - paddle - REACH / 2;
    right = off < -8 ? -2 : off < 0 ? -1 : off < 8 ? 1 : 2;
    down = -2;
    y = FLOOR - BALL;
  } else if (y > HEIGHT - BALL) {
    // Lost: it is served again.
    x = 33, y = 90, right = 1, down = 2;
  }
  if (left == 0) build();
  tft.fillRect(x, y, BALL, BALL, ST77XX_WHITE);
}
