// A fixed, local source for the 05:00–05:10 reference case in Optiflow #257.
// No caller-supplied filter syntax or unbounded lavfi sources.
const checkpoints = [[8999, false], [9000, true], [9299, true], [9300, false]];

export function seekFixture() {
  const target = {
    start_milliseconds: 300000, duration_milliseconds: 10000,
    first_frame: 9000, frame_count: 300, first_audio_sample: 14400000, audio_sample_count: 480000,
    source_crop: {x: 438, y: 0, width: 404, height: 720},
  };
  return {
    target, maxBytes: 256 * 1024 * 1024,
    expected: {width: 1280, height: 720, duration_seconds: 312, frames: 9360, audio: true},
    sources: [
      "-f", "lavfi", "-i", "testsrc2=size=404x720:rate=30:duration=312",
      "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000:duration=312"
    ],
    filters: [
      "pad=1280:720:438:0:color=0x162837", "setsar=1",
      "drawbox=x=600:y=320:w=80:h=80:color=black:t=fill",
      "drawbox=x=600:y=320:w=80:h=80:color=white:t=fill:enable='between(n,9000,9299)'"
    ],
    measure: [
      "select='" + checkpoints.map(([n]) => "eq(n," + n + ")").join("+") + "'",
      "crop=48:48:616:336", "signalstats", "metadata=mode=print:key=lavfi.signalstats.YAVG:file=-"
    ].join(",")
  };
}

export function validateMarkers(stdout) {
  const lines = stdout.trim().split(/\r?\n/);
  if (lines.length !== 2 * checkpoints.length) throw Error("expected four decoded marker observations");
  return checkpoints.map(([frame, bright], index) => {
    const timing = /^frame:\s*(\d+)\s+pts:\s*(-?\d+)\s+pts_time:\s*\S+\s*$/.exec(lines[2 * index]);
    const value = /^lavfi\.signalstats\.YAVG=(\d+(?:\.\d+)?)\s*$/.exec(lines[2 * index + 1]);
    // Source video uses the independently checked 1/30000 time base at 30 fps.
    if (!timing || Number(timing[1]) !== index || Number(timing[2]) !== frame * 1000 || !value) {
      throw Error("missing or mistimed decoded marker at frame " + frame);
    }
    const luma = Number(value[1]);
    if (!Number.isFinite(luma) || luma > 255 || (bright ? luma < 210 : luma > 40)) {
      throw Error("unexpected marker brightness at frame " + frame);
    }
    return {frame, pts: Number(timing[2]), luma};
  });
}
