/// Measure attack and held blocks separately. Scheduling and thermal load can
/// change wall time, so report the results without making them a pass criterion.
template<class Host>
void timings(Host &host, const char *format, Chunk initial, uint32_t frames) {
    const double deadline = frames * 1.0e6 / 48000.;
    constexpr int warmup = 4;
    constexpr int trials = 51;
    constexpr int sustainBlocks = 9;
    REQUIRE(host.load(initial));
    for (int which : {0, 1}) {
        host.set(model, which);
        for (int count : {1, 10, 64, 88}) {
            Score keys;
            for (int i = 0; i < count; ++i) {
                int key = std::clamp(60 - count / 2, 21, 109 - count) + i;
                keys.push_back({0, Kind::strike, key, .76, key});
            }
            Sound out;
            out.reserve(frames);
            std::vector<double> attacks, held;
            size_t lateCpu = 0;
            double maxCpu = 0.;
            attacks.reserve(trials);
            held.reserve(trials * sustainBlocks);
            for (int rep = -warmup; rep < trials; ++rep) {
                host.reset();
                for (int block = 0; block <= sustainBlocks; ++block) {
                    out.clear();
                    TimeSample time{};
                    host.template render<float>(out, block * frames, frames,
                        block == 0 ? Points(keys) : Points{}, &time);
                    if (rep >= 0) {
                        (block ? held : attacks).push_back(time.elapsed);
                        lateCpu += time.cpu > deadline;
                        maxCpu = std::max(maxCpu, time.cpu);
                    }
                }
                REQUIRE(rms(out, 0, out.size()) > 1e-5);
            }
            std::sort(attacks.begin(), attacks.end());
            std::sort(held.begin(), held.end());
            auto misses = [deadline](const auto &times) -> size_t {
                return times.end() - std::upper_bound(times.begin(), times.end(), deadline);
            };
            std::printf("%s %s %d keys @%u: median attack %.1f us (%.1f%%), held %.1f us (%.1f%%), "
                        "p95 attack %.1f us, held %.1f us, late %zu/%zu attacks, %zu/%zu held, "
                        "CPU max %.1f us, CPU late %zu\n",
                        format, which ? "upright" : "grand", count, unsigned(frames),
                        attacks[trials / 2], 100. * attacks[trials / 2] / deadline,
                        held[held.size() / 2], 100. * held[held.size() / 2] / deadline,
                        attacks[trials * 95 / 100], held[held.size() * 95 / 100],
                        misses(attacks), attacks.size(), misses(held), held.size(), maxCpu, lateCpu);
        }
    }
    host.reset();
    REQUIRE(host.load(initial));
}
