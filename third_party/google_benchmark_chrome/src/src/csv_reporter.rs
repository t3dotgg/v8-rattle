// Copyright 2015 Google Inc. All rights reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/google_benchmark_chrome/src/src/csv_reporter.cc

use crate::lib::tree;
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::boolalpha_plain;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::map::{eq_tree_const_iterator, ne_tree_const_iterator};
use crate::lib::memory::allocator;
use crate::lib::ostream::{print_i8, print_str, print_string};
use crate::lib::string::{eq_str, string};
use crate::lib::vector::vector;
use crate::test_::benchmarks::cpp::copies::lib::string::add;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkReporter, BenchmarkReporterContext, BenchmarkReporterRun, CSVReporter, RunType, get_time_unit_string,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{Skipped, StatisticUnit};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::complexity::get_big_o_string;
use crate::third_party::google_benchmark_chrome::src::src::log::{get_null_log_instance, shl_i8, shl_string};
use rt::{Place as _, Ptr, Text as _};

// File format reference: http://edoceo.com/utilitas/csv-file-format.

pub static ELEMENTS: rt::Late<vector<Ptr<i8>, allocator<Ptr<i8>>>> = rt::Late::zeroed();

pub unsafe fn start_elements() {
    *ELEMENTS.start().m() = vector::from_initializer_list(initializer_list::of(&[
        c"name".p(),
        c"iterations".p(),
        c"real_time".p(),
        c"cpu_time".p(),
        c"time_unit".p(),
        c"bytes_per_second".p(),
        c"items_per_second".p(),
        c"label".p(),
        c"error_occurred".p(),
        c"error_message".p(),
    ]));
    rt::at_exit!(ELEMENTS.start());
}

pub unsafe fn csv_escape(ret: Ptr<string>, s: Ptr<string>) {
    rt::scoped!(string, tmp = string::new());
    tmp.reserve(s.size().wrapping_add(2));
    for c in rt::values(s.begin().__i, s.end().__i) {
        match c as u8 {
            b'"' => {
                tmp.add_assign_2(c"\"\"".p());
            }
            _ => {
                tmp.add_assign_i8(c);
            }
        }
    }
    rt::object!(string, t = add(b'"' as i8, tmp.p()));
    crate::src::copies::lib::string::add(ret, t, b'"' as i8);
}

impl CSVReporter {
    pub unsafe fn report_context(&self, context: Ptr<BenchmarkReporterContext>) -> bool {
        BenchmarkReporter::print_basic_context(self.get_error_stream(), context);
        true
    }

    pub unsafe fn report_runs(&self, reports: Ptr<vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>>) {
        let out = self.get_output_stream();
        if !self.printed_header {
            // save the names of all the user counters
            for run in rt::each(reports.begin().__i, reports.end().__i) {
                let begin = run.counters.begin();
                let end = run.counters.end();
                while ne_tree_const_iterator(begin, end) {
                    'next: {
                        let cnt = begin.deref();
                        if eq_str(cnt.first.p(), c"bytes_per_second".p())
                            || eq_str(cnt.first.p(), c"items_per_second".p())
                        {
                            break 'next;
                        }
                        self.user_counter_names.insert_copy_3(cnt.first.p());
                    }
                    begin.inc();
                }
            }
            // print the header
            let b = ELEMENTS.p().begin();
            while !eq_wrap_iter(b, ELEMENTS.p().end()) {
                print_str(out, *b.post_inc(0).deref());
                if !eq_wrap_iter(b, ELEMENTS.p().end()) {
                    print_str(out, c",".p());
                }
            }
            let b = self.user_counter_names.begin_mut();
            while tree::ne_tree_const_iterator(b, self.user_counter_names.end_mut()) {
                print_str(print_string(print_str(out, c",\"".p()), b.post_inc(0).deref()), c"\"".p());
            }
            print_str(out, c"\n".p());
            self.m().printed_header = true;
        } else {
            // check that all the current counters are saved in the name set
            for run in rt::each(reports.begin().__i, reports.end().__i) {
                let begin = run.counters.begin();
                let end = run.counters.end();
                while ne_tree_const_iterator(begin, end) {
                    'next: {
                        let cnt = begin.deref();
                        if eq_str(cnt.first.p(), c"bytes_per_second".p())
                            || eq_str(cnt.first.p(), c"items_per_second".p())
                        {
                            break 'next;
                        }
                        shl_i8::<51>(
                            shl_string(
                                shl_i8::<16>(
                                    shl_i8::<43>(
                                        get_null_log_instance(),
                                        Ptr::new(rt::literal(b"All counters must be present in each run. \0")),
                                    ),
                                    Ptr::new(rt::literal(b"Counter named \"\0")),
                                ),
                                cnt.first.p(),
                            ),
                            Ptr::new(rt::literal(b"\" was not in a run after being added to the header\0")),
                        );
                    }
                    begin.inc();
                }
            }
        }
        // print results for each run
        for run in rt::each(reports.begin().__i, reports.end().__i) {
            self.print_run_data(run);
        }
    }

    pub unsafe fn print_run_data(&self, run: Ptr<BenchmarkReporterRun>) {
        let out = self.get_output_stream();
        {
            rt::object!(string, t = run.benchmark_name());
            rt::object!(string, t_2 = csv_escape(t));
            print_str(print_string(out, t_2), c",".p());
        }
        if !matches!(run.skipped, Skipped::NotSkipped) {
            print_string(
                out,
                Ptr::to(
                    &mut rt::scoped(string::with_n(
                        ELEMENTS.p().size().wrapping_sub(3),
                        b',' as i8,
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            print_str(
                out.shl_2(Some(boolalpha_plain)).shl_bool(matches!(run.skipped, Skipped::SkippedWithError)),
                c",".p(),
            );
            {
                rt::object!(string, t = csv_escape(run.skip_message.p()));
                print_str(print_string(out, t), c"\n".p());
            }
            return;
        }
        // Do not print iteration on bigO and RMS report
        if !run.report_big_o && !run.report_rms {
            out.shl_isize(run.iterations);
        }
        print_str(out, c",".p());
        if !matches!(run.run_type, RunType::RT_Aggregate) || matches!(run.aggregate_unit, StatisticUnit::Time) {
            print_str(out.shl_f64(run.get_adjusted_real_time()), c",".p());
            print_str(out.shl_f64(run.get_adjusted_cpu_time()), c",".p());
        } else {
            print_str(out.shl_f64(run.real_accumulated_time), c",".p());
            print_str(out.shl_f64(run.cpu_accumulated_time), c",".p());
        }
        // Do not print timeLabel on bigO and RMS report
        if run.report_big_o {
            rt::object!(string, t = get_big_o_string(run.complexity));
            print_string(out, t);
        } else if !run.report_rms && !matches!(run.aggregate_unit, StatisticUnit::Percentage) {
            print_str(out, get_time_unit_string(run.time_unit));
        }
        print_str(out, c",".p());
        if ne_tree_const_iterator(
            run.counters.find_less::<[i8; 17]>(Ptr::new(rt::literal(b"bytes_per_second\0"))),
            run.counters.end(),
        ) {
            out.shl_f64(*run.counters.at_i8::<17>(Ptr::new(rt::literal(b"bytes_per_second\0"))).to_f64());
        }
        print_str(out, c",".p());
        if ne_tree_const_iterator(
            run.counters.find_less::<[i8; 17]>(Ptr::new(rt::literal(b"items_per_second\0"))),
            run.counters.end(),
        ) {
            out.shl_f64(*run.counters.at_i8::<17>(Ptr::new(rt::literal(b"items_per_second\0"))).to_f64());
        }
        print_str(out, c",".p());
        if !run.report_label.empty() {
            rt::object!(string, t = csv_escape(run.report_label.p()));
            print_string(out, t);
        }
        print_str(out, c",,".p()); // for error_occurred and error_message
        // Print user counters
        let begin = self.user_counter_names.begin_mut();
        let end = self.user_counter_names.end_mut();
        while tree::ne_tree_const_iterator(begin, end) {
            let ucn = begin.deref();
            let it = run.counters.find(ucn);
            if eq_tree_const_iterator(it, run.counters.end()) {
                print_str(out, c",".p());
            } else {
                print_str(out, c",".p()).shl_f64(*it.arrow().second.to_f64());
            }
            begin.inc();
        }
        print_i8(out, b'\n' as i8);
    }

    pub unsafe fn list(&self, benchmarks: Ptr<vector<BenchmarkInstance, allocator<BenchmarkInstance>>>) {
        let out = self.get_output_stream();
        print_str(out, c"name\n".p());
        for benchmark in rt::each(benchmarks.begin().__i, benchmarks.end().__i) {
            rt::object!(string, t = benchmark.name().str());
            rt::object!(string, t_2 = csv_escape(t));
            print_str(print_string(out, t_2), c"\n".p());
        }
    }
}
