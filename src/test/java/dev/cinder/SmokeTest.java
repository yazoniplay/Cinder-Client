package dev.cinder;

import static org.junit.jupiter.api.Assertions.assertEquals;

import org.junit.jupiter.api.Test;

class SmokeTest {
	@Test
	void modIdIsCinder() {
		assertEquals("cinder", Cinder.MOD_ID);
	}
}
