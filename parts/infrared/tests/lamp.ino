// A lamp with a remote control, as the library IRremote hears it: a button
// turns it on, and two make it brighter or dimmer on a pin with a ~.
//
//   2    OUT of the receiver
//   9    lamp, through its resistor

#include <IRremote.hpp>

const int RECEIVER = 2;
const int LAMP = 9;
const int MOST = 8;

// What the buttons send.
const int PLAY = 0x43;
const int MORE = 0x15;
const int LESS = 0x07;

bool isOn = false;
int bright = MOST / 2;

void setup() {
  pinMode(LAMP, OUTPUT);
  IrReceiver.begin(RECEIVER);
}

void loop() {
  if (!IrReceiver.decode()) return;
  int button = IrReceiver.decodedIRData.command;
  // While a button is held the remote says it again, and again.
  bool isHeld = IrReceiver.decodedIRData.flags & IRDATA_FLAGS_IS_REPEAT;
  IrReceiver.resume();

  if (button == PLAY && !isHeld) isOn = !isOn;
  if (button == MORE && isOn) bright = min(bright + 1, MOST);
  if (button == LESS && isOn) bright = max(bright - 1, 1);
  analogWrite(LAMP, isOn ? bright * 32 - 1 : 0);
}
