export type LngLat = [number, number];

const EARTH_RADIUS = 6_371_000;

export function haversine(a: LngLat, b: LngLat): number {
  const lat1 = (a[1] * Math.PI) / 180;
  const lat2 = (b[1] * Math.PI) / 180;
  const dLat = lat2 - lat1;
  const dLon = ((b[0] - a[0]) * Math.PI) / 180;
  const h =
    Math.sin(dLat / 2) ** 2 +
    Math.cos(lat1) * Math.cos(lat2) * Math.sin(dLon / 2) ** 2;
  return 2 * EARTH_RADIUS * Math.asin(Math.min(1, Math.sqrt(h)));
}

export function bearing(from: LngLat, to: LngLat): number {
  const lat1 = (from[1] * Math.PI) / 180;
  const lat2 = (to[1] * Math.PI) / 180;
  const dLon = ((to[0] - from[0]) * Math.PI) / 180;
  const y = Math.sin(dLon) * Math.cos(lat2);
  const x = Math.cos(lat1) * Math.sin(lat2) - Math.sin(lat1) * Math.cos(lat2) * Math.cos(dLon);
  return ((Math.atan2(y, x) * 180) / Math.PI + 360) % 360;
}

export function cumulativeDistances(points: LngLat[]): number[] {
  const cumulative = new Array<number>(points.length).fill(0);
  for (let index = 1; index < points.length; index += 1) {
    cumulative[index] = cumulative[index - 1] + haversine(points[index - 1], points[index]);
  }
  return cumulative;
}

export function polylineLength(points: LngLat[]): number {
  let total = 0;
  for (let index = 1; index < points.length; index += 1) {
    total += haversine(points[index - 1], points[index]);
  }
  return total;
}

export interface NearestResult {
  index: number;
  distanceM: number;
  alongM: number;
  point: LngLat;
}

export function nearestOnRoute(
  position: LngLat,
  points: LngLat[],
  cumulative: number[],
  startIndex = 0,
  windowSize = 30,
): NearestResult {
  if (points.length < 2) {
    return { index: 0, distanceM: 0, alongM: 0, point: position };
  }
  const start = Math.max(0, Math.min(points.length - 2, startIndex - windowSize));
  const end = Math.min(points.length - 2, startIndex + windowSize);
  const lat0 = (position[1] * Math.PI) / 180;
  const metersPerLon = 111_320 * Math.cos(lat0);
  const metersPerLat = 110_540;
  const px = position[0] * metersPerLon;
  const py = position[1] * metersPerLat;

  let best: NearestResult = {
    index: start,
    distanceM: Number.POSITIVE_INFINITY,
    alongM: cumulative[start] ?? 0,
    point: position,
  };

  for (let index = start; index <= end; index += 1) {
    const a = points[index];
    const b = points[index + 1];
    if (!a || !b) continue;
    const ax = a[0] * metersPerLon;
    const ay = a[1] * metersPerLat;
    const bx = b[0] * metersPerLon;
    const by = b[1] * metersPerLat;
    const dx = bx - ax;
    const dy = by - ay;
    const lengthSq = dx * dx + dy * dy;
    let t = lengthSq > 0 ? ((px - ax) * dx + (py - ay) * dy) / lengthSq : 0;
    t = Math.max(0, Math.min(1, t));
    const cx = ax + dx * t;
    const cy = ay + dy * t;
    const distance = Math.hypot(px - cx, py - cy);
    if (distance < best.distanceM) {
      const segmentLength = Math.hypot(dx, dy);
      best = {
        index,
        distanceM: distance,
        alongM: (cumulative[index] ?? 0) + segmentLength * t,
        point: [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t],
      };
    }
  }
  return best;
}

export interface PointAtDistance {
  point: LngLat;
  heading: number;
  index: number;
}

export function pointAtDistance(
  points: LngLat[],
  cumulative: number[],
  distance: number,
): PointAtDistance {
  const total = cumulative[cumulative.length - 1] ?? 0;
  const target = Math.max(0, Math.min(total, distance));
  let low = 0;
  let high = cumulative.length - 1;
  while (low < high - 1) {
    const middle = Math.floor((low + high) / 2);
    if (cumulative[middle] <= target) low = middle;
    else high = middle;
  }
  const a = points[low] ?? points[0];
  const b = points[low + 1] ?? a;
  const segment = (cumulative[low + 1] ?? cumulative[low]) - cumulative[low];
  const t = segment > 0 ? (target - cumulative[low]) / segment : 0;
  return {
    point: [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t],
    heading: bearing(a, b),
    index: low,
  };
}

export function bboxCenter(bbox: [number, number, number, number]): LngLat {
  return [(bbox[0] + bbox[2]) / 2, (bbox[1] + bbox[3]) / 2];
}

export function formatCoordinate(value: number, positive: string, negative: string): string {
  const direction = value >= 0 ? positive : negative;
  return `${Math.abs(value).toFixed(4)}° ${direction}`;
}
