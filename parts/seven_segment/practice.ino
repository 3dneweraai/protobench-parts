byte d[] = {63,6,91,79,102,109,125,7,127,111};

void setup() {
  for (int n = 2; n < 9; n++)
    pinMode(n, OUTPUT);
}

void loop() {
  int digit = millis() / 1000 % 10;
  for (int n = 0; n < 7; n++)
    digitalWrite(n + 2, bitRead(d[digit], n));
}
