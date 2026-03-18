#include "Dialogs.r"

resource 'ALRT' (128) {
	{ 40, 40, 180, 400 },
	128,
	{
		OK, visible, sound1,
		OK, visible, sound1,
		OK, visible, sound1,
		OK, visible, sound1,
	},
	centerMainScreen
};

resource 'DITL' (128) {
	{
		{ 100, 270, 120, 340 },
		Button { enabled, "OK" };

		{ 10, 10, 90, 340 },
		StaticText { enabled,
			"Hello from Rust on Mac SE!\r"
			"\r"
			"fib(^1) = ^0\r"
			"Time: ^2"
		};
	}
};
