-- The CI part of the devtel report, for the last $DAYS days (mise run
-- devtel-ci-report, and the end of mise run devtel-report). $BRANCH is a
-- branch name, or null for every branch.
--
-- Times count only whole runs that passed: a cancelled or failed run stops
-- early, and an attempt that ran some jobs again is not a whole run.
create or replace temp view ci_all as
  select * from devtel_ci_runs
  where start_ts >= now() - to_days($DAYS) and ($BRANCH is null or branch = $BRANCH);
create or replace temp view ci_runs as
  select * from ci_all where result = 'success' and not partial;
create or replace temp view ci_jobs as
  select j.*, r.start_ts as run_start from devtel_ci_jobs j join ci_runs r using (trace_id);
create or replace temp view ci_steps as
  select s.*, j.job, j.cpu from devtel_ci_steps s join ci_jobs j using (trace_id, job_span_id);

.print '== CI: runs that passed, from creation to the end of the last job (minutes)'
select a.event, count(*) filter (where a.result = 'success' and not a.partial) as passed,
  round(median(a.minutes) filter (where a.result = 'success' and not a.partial), 1) as median_min,
  round(quantile_cont(a.minutes, 0.9) filter (where a.result = 'success' and not a.partial), 1) as p90_min,
  round(median(r.runner_min), 1) as runner_min,
  round(median(r.longest_wait_min), 1) as longest_wait_min,
  count(*) filter (where a.result = 'failure') as failed,
  count(*) filter (where a.result = 'cancellation') as cancelled
from ci_all a left join (select trace_id, sum(seconds) / 60.0 as runner_min, max(queue_s) / 60.0 as longest_wait_min from ci_jobs group by 1) r using (trace_id)
group by 1 order by passed desc;

.print '== CI: trend by week (runs that passed)'
select strftime(date_trunc('week', start_ts), '%Y-%m-%d') as week_of, count(*) as passed,
  round(median(minutes), 1) as median_min, round(quantile_cont(minutes, 0.9), 1) as p90_min
from ci_runs group by 1 order by 1;

-- A job's time starts when its runner does. The wait for a runner depends on
-- how many other runs there are, not on the jobs, so it stands on its own.
.print '== CI: jobs (shards counted as one job; wait_s is the wait for a runner, not part of the job)'
select job, count(*) as jobs, round(median(seconds)) as median_s, round(quantile_cont(seconds, 0.9)) as p90_s,
  round(median(queue_s)) as wait_s, round(quantile_cont(queue_s, 0.9)) as p90_wait_s,
  round(median(epoch_ms(start_ts) - epoch_ms(run_start)) / 1000.0) as starts_at_s,
  max(end_ts)::date as last_day
from ci_jobs group by 1 order by median_s desc;

.print '== CI: the slowest job of each run, and how far it is ahead of the next job'
with longest as (
  select trace_id, job, max(seconds) as seconds from ci_jobs group by all
),
ranked as (
  select *, row_number() over w as place, lead(job) over w as next_job, seconds - lead(seconds) over w as ahead_s
  from longest window w as (partition by trace_id order by seconds desc)
)
select job, count(*) as runs, round(100.0 * count(*) / sum(count(*)) over (), 1) as pct,
  round(median(seconds)) as median_s, mode(next_job) as next_job, round(median(ahead_s)) as median_ahead_s
from ranked where place = 1 group by 1 order by runs desc;

.print '== CI: main steps, and the build and test time inside the test steps (median of 10 s or more)'
with named as (
  select job, kind <> 'step' as inside, case when kind = 'step' then left(step, 50) else '  of which: ' || step end as step,
    seconds, tests
  from ci_steps
)
select job, step, count(*) as steps, round(median(seconds)) as median_s, round(quantile_cont(seconds, 0.9)) as p90_s,
  median(tests)::integer as tests
from named group by job, inside, step having median(seconds) >= 10
order by job, inside, median_s desc;

.print '== CI: build and test time by runner processor (compare only like with like)'
select job, cpu, count(*) filter (where kind = 'test run') as runs,
  round(median(seconds) filter (where kind = 'test build')) as build_s,
  round(median(seconds) filter (where kind = 'test run')) as test_s
from ci_steps where kind in ('test build', 'test run') and cpu is not null
group by all order by job, runs desc;

.print '== CI: slowest tests of the last 30 runs that passed (only times of 10 s or more are stored)'
select t.test_binary, left(t.test, 80) as test, count(*) as runs, round(median(t.seconds)) as median_s,
  round(quantile_cont(t.seconds, 0.9)) as p90_s, max(t.end_ts)::date as last_day
from devtel_ci_tests t join (from ci_runs order by start_ts desc limit 30) using (trace_id)
group by all order by median_s desc limit 25;
