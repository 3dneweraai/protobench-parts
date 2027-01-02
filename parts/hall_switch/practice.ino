volatile unsigned long passes = 0;

void count() {
  passes++;
}

void setup() {
  Serial.begin(9600);
  pinMode(2, INPUT_PULLUP);
  attachInterrupt(digitalPinToInterrupt(2),
                  count, FALLING);
}

void loop() {
  Serial.println(passes);
  delay(500);
}
