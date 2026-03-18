#include "Dialogs.r"

resource 'ALRT' (128) {
	{ 40, 40, 160, 360 },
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
		{ 80, 230, 100, 300 },
		Button { enabled, "OK" };

		{ 10, 10, 70, 300 },
		StaticText { enabled, "Hello from Rust on Mac SE!" };
	}
};
