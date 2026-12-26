import sys

def main(path):
    rallies, current_frames, current_hits = [], [], []
    last_goal_elapsed = 0.0

    with open(path) as f:
        for line in f:
            parts = line.strip().split(',')
            if not parts:
                continue
            if parts[0] == 'F':
                current_frames.append(parts)
            elif parts[0] == 'H':
                current_hits.append(parts)
            elif parts[0] == 'G':
                goal_elapsed = float(parts[1])
                rallies.append((current_frames, current_hits, last_goal_elapsed, goal_elapsed, parts))
                current_frames, current_hits = [], []
                last_goal_elapsed = goal_elapsed

    if current_frames:
        rallies.append((current_frames, current_hits, last_goal_elapsed, float(current_frames[-1][1]), None))

    print(f"{'rally':>5} {'dur(s)':>7} {'hits':>4} {'win':>3} {'peak spd':>9} {'last spd':>9}")
    total_dur = total_hits = 0
    per_rally = []
    for i, (frames, hits, t0, t1, goal) in enumerate(rallies):
        speeds = [float(f[8]) for f in frames]
        peak = max(speeds) if speeds else 0.0
        last = float(frames[-1][8]) if frames else 0.0
        dur = t1 - t0
        total_dur += dur
        total_hits += len(hits)
        winner = goal[2] if goal else '?'
        per_rally.append((dur, len(hits), peak))
        print(f"{i+1:>5} {dur:>7.1f} {len(hits):>4} {winner:>3} {peak:>9.0f} {last:>9.0f}")

    n = len(per_rally)
    if n:
        avg_dur = total_dur / n
        avg_hits = total_hits / n
        print(f"\n{n} rallies | avg {avg_dur:.1f}s per rally, avg {avg_hits:.1f} hits per rally")
        print(f"longest rally: {max(r[0] for r in per_rally):.1f}s | shortest: {min(r[0] for r in per_rally):.1f}s")
        print(f"total hits logged: {total_hits}")

if __name__ == '__main__':
    main(sys.argv[1] if len(sys.argv) > 1 else 'demo_log.csv')
