// What A0 reads with the strip straight and bent at 90 degrees: measure yours.
const int STRAIGHT = 668;
const int BENT = 440;

void setup() {
  Serial.begin(9600);
}

void loop() {
  int reading = analogRead(A0);
  int degrees = map(reading, STRAIGHT, BENT, 0, 90);
  Serial.println(constrain(degrees, 0, 180));
  delay(200);
}
