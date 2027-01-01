bool wasThere = false;

void setup() {
  Serial.begin(9600);
  pinMode(2, INPUT_PULLUP);
}

void loop() {
  bool isThere = digitalRead(2) == LOW;
  if (isThere != wasThere) {
    Serial.println(isThere ? "got there" : "left");
    wasThere = isThere;
    delay(20);  // Lets the contacts stop bouncing.
  }
}
