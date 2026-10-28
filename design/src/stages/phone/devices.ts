/**
 * Phone presets and the system-bar geometry the stage derives from them.
 *
 * Sizes are CSS px (= Android dp). Bar heights follow AOSP defaults where they
 * are fixed (24 dp gesture inset, 48 dp three-button bar, 24 dp landscape
 * status bar); the portrait status bar grows to fit the punch hole, so its
 * height per device is an approximation, not a measurement.
 */

export type DeviceId = "pixel8" | "s24" | "small" | "large" | "custom";
export type NavStyle = "gesture" | "buttons";

export type Device = {
	label: string;
	/** Portrait screen size. */
	width: number;
	height: number;
	/** Portrait status bar height; also the cutout depth when the phone is rotated. */
	statusBar: number;
	/** Punch-hole camera diameter; 0 for no cutout. */
	hole: number;
	/** Screen corner radius. */
	radius: number;
};

export const DEVICES: Record<DeviceId, Device> = {
	pixel8: { label: "Pixel 8", width: 412, height: 915, statusBar: 40, hole: 13, radius: 34 },
	s24: { label: "Galaxy S24", width: 360, height: 780, statusBar: 36, hole: 11, radius: 30 },
	small: { label: "Small phone", width: 360, height: 640, statusBar: 24, hole: 0, radius: 10 },
	large: { label: "Large phone", width: 430, height: 932, statusBar: 40, hole: 13, radius: 36 },
	custom: { label: "Custom", width: 390, height: 844, statusBar: 36, hole: 12, radius: 30 },
};

export const DEVICE_IDS = Object.keys(DEVICES) as DeviceId[];

export const GESTURE_INSET = 24;
export const BUTTON_BAR = 48;
export const LANDSCAPE_STATUS_BAR = 24;

export type Edges = { top: number; right: number; bottom: number; left: number };

export type Geometry = {
	device: Device;
	/** Screen size as shown (swapped in landscape). */
	width: number;
	height: number;
	landscape: boolean;
	/** Space taken by the status bar, the navigation bar and (landscape) the cutout. */
	bars: Edges;
	/** Where the navigation bar sits: bottom, or right for three buttons in landscape. */
	navSide: "bottom" | "right";
	/** Content box offsets inside the screen: the bars when not edge-to-edge, else 0. */
	content: Edges;
	/** The `--safe-*` values: the bars when edge-to-edge, else 0. */
	safe: Edges;
};

const ZERO: Edges = { top: 0, right: 0, bottom: 0, left: 0 };

/**
 * Landscape is the phone turned counter-clockwise (ROTATION_90): the cutout
 * ends up on the left and the three-button bar on the right, as on a Pixel.
 * Gesture navigation stays at the bottom.
 */
export function geometry(
	device: Device,
	options: { landscape: boolean; nav: NavStyle; edgeToEdge: boolean },
): Geometry {
	const { landscape, nav, edgeToEdge } = options;
	const navSize = nav === "buttons" ? BUTTON_BAR : GESTURE_INSET;
	const navSide = landscape && nav === "buttons" ? "right" : "bottom";
	const bars: Edges = landscape
		? {
				top: LANDSCAPE_STATUS_BAR,
				right: navSide === "right" ? navSize : 0,
				bottom: navSide === "bottom" ? navSize : 0,
				left: device.hole ? device.statusBar : 0,
			}
		: { top: device.statusBar, right: 0, bottom: navSize, left: 0 };

	return {
		device,
		width: landscape ? device.height : device.width,
		height: landscape ? device.width : device.height,
		landscape,
		bars,
		navSide,
		content: edgeToEdge ? ZERO : bars,
		safe: edgeToEdge ? bars : ZERO,
	};
}
