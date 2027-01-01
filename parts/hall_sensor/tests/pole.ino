void setup() {
  Serial.begin(9600);
}

void loop() {
  static int last = 2;
  int reading = analogRead(A0);
  int now = 0;
  if (reading > 560) now = 1;
  if (reading < 464) now = -1;
  if (now != last) Serial.println(now > 0 ? "south" : now < 0 ? "north" : "none");
  last = now;
  delay(10);
}
