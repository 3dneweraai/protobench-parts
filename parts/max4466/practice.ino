void setup() { Serial.begin(9600); }

void loop() {
  int low = 1023, high = 0;
  for (int n = 0; n < 450; n++) {  // 50 ms
    int now = analogRead(A0);
    low = min(low, now);
    high = max(high, now);
  }
  Serial.println(high - low);
}
