// With `p` from the computer, the pull-up of the pin holds OUT1 up.
const int OUT1_PIN = 2;

void setup() {
  Serial.begin(9600);
  pinMode(OUT1_PIN, INPUT);
  pinMode(LED_BUILTIN, OUTPUT);
}

void loop() {
  if (Serial.read() == 'p') {
    pinMode(OUT1_PIN, INPUT_PULLUP);
  }
  digitalWrite(LED_BUILTIN, digitalRead(OUT1_PIN));
}
