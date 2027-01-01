// The number of this device, from 0 to 15, set before it is turned on.
const byte PINS[] = {2, 3, 4, 5};

byte readAddress() {
  byte address = 0;
  for (byte i = 0; i < 4; i++) {
    bitWrite(address, i, !digitalRead(PINS[i]));
  }
  return address;
}

void setup() {
  Serial.begin(9600);
  for (byte i = 0; i < 4; i++) pinMode(PINS[i], INPUT_PULLUP);
}

void loop() {
  static int last = -1;
  int address = readAddress();
  if (address != last) {
    Serial.print("address ");
    Serial.println(address);
    last = address;
  }
}
