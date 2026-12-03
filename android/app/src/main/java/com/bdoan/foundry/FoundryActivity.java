package com.bdoan.foundry;

import com.bdoan.kiln.MainActivity;

/**
 * Foundry's activity. Everything Kiln's MainActivity does (load libfoundry.so, the text field
 * behind kiln::text_input with the keyboard's height, frame pacing) comes from it unchanged.
 *
 * Foundry-only Android work lands here as the device experiments need it (docs/ROADMAP.md, M0b):
 * fold posture and hinge bounds from Jetpack WindowManager (S6), and the Storage Access Framework
 * folder picker for project import/export (M1).
 */
public class FoundryActivity extends MainActivity {
}
