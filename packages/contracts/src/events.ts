/**
 * Backend -> frontend event names.
 *
 * Future events follow `dopet://<module>/<event>`. v0.0.1 emits no
 * events to the frontend; the frontend only invokes commands.
 */

export type DopetEventName = string;
