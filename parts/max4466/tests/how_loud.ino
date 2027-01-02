// The highest less the lowest of 50 ms, in volts.
void setup() {
  Serial.begin(9600);
}

void loop() {
  int low = 1023, high = 0;
  for (long end = millis() + 50; millis() < end;) {
    int now = analogRead(A0);
    low = min(low, now);
    high = max(high, now);
  }
  Serial.print((high - low) * 5.0 / 1023);
  Serial.println(" V");
}
