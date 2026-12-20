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
use crate::lib::ios::boolalpha;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::map::{MapConstIteratorCounter, UserCounters, eq_tree_const_iterator, ne_tree_const_iterator};
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_i8, print_str, print_string};
use crate::lib::set::SetStringString;
use crate::lib::string::{eq_str, string};
use crate::lib::tree::{TreeNodeCounter, __tree_const_iterator, __tree_node};
use crate::lib::vector::vector;
use crate::src::copies::lib::string::add_string;
use crate::test_::benchmarks::cpp::copies::lib::string::add;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkName, BenchmarkReporter, BenchmarkReporterContext, BenchmarkReporterRun, CSVReporter, RunType,
    get_time_unit_string,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{Skipped, StatisticUnit};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::complexity::get_big_o_string;
use crate::third_party::google_benchmark_chrome::src::src::log::{get_null_log_instance, shl_i8_array, shl_string};

// File format reference: http://edoceo.com/utilitas/csv-file-format.

pub static ELEMENTS: rt::Late<vector<*const i8, allocator<*const i8>>> = rt::Late::zeroed();

pub unsafe fn start_elements() {
    *ELEMENTS.start() =
        vector::<*const i8, allocator<*const i8>>::from_initializer_list(initializer_list::<*const i8>::of(&[
            c"name".as_ptr(),
            c"iterations".as_ptr(),
            c"real_time".as_ptr(),
            c"cpu_time".as_ptr(),
            c"time_unit".as_ptr(),
            c"bytes_per_second".as_ptr(),
            c"items_per_second".as_ptr(),
            c"label".as_ptr(),
            c"error_occurred".as_ptr(),
            c"error_message".as_ptr(),
        ]));
    rt::at_exit!(ELEMENTS.start());
}

pub unsafe fn csv_escape(ret: *mut string, s: *const string) {
    rt::scoped!(string, tmp = string::new());
    string::reserve(&raw mut tmp, string::size(s).wrapping_add(2));
    for c in rt::values(string::begin(s).__i, string::end(s).__i) {
        match c as u8 {
            b'"' => {
                string::add_assign_2(&raw mut tmp, c"\"\"".as_ptr());
            }
            _ => {
                string::add_assign_i8(&raw mut tmp, c);
            }
        }
    }
    {
        rt::temp!(t, string);
        add(t.p(), b'"' as i8, &raw const tmp);
        add_string(ret, t.live(), b'"' as i8);
    }
}

impl CSVReporter {
    pub unsafe fn report_context(this: *mut Self, context: *const BenchmarkReporterContext) -> bool {
        BenchmarkReporter::print_basic_context(
            BenchmarkReporter::get_error_stream(this as *const BenchmarkReporter),
            context,
        );
        true
    }

    pub unsafe fn report_runs(
        this: *mut Self,
        reports: *const vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>,
    ) {
        let out = BenchmarkReporter::get_output_stream(this as *const BenchmarkReporter);
        if !(*this).printed_header {
            // save the names of all the user counters
            for run in rt::each(
                vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::begin(reports).__i,
                vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::end(reports).__i,
            ) {
                let mut begin = UserCounters::begin(&raw const (*run).counters);
                let end = UserCounters::end(&raw const (*run).counters);
                while ne_tree_const_iterator::<string, Counter, TreeNodeCounter>(begin, end) {
                    'next: {
                        let cnt = MapConstIteratorCounter::deref(&raw const begin);
                        if eq_str(&raw const (*cnt).first, c"bytes_per_second".as_ptr())
                            || eq_str(&raw const (*cnt).first, c"items_per_second".as_ptr())
                        {
                            break 'next;
                        }
                        SetStringString::insert_copy_string(
                            &raw mut (*this).user_counter_names,
                            &raw const (*cnt).first,
                        );
                    }
                    MapConstIteratorCounter::inc(&raw mut begin);
                }
            }
            // print the header
            let mut b = vector::<*const i8, allocator<*const i8>>::begin(ELEMENTS.p());
            while !eq_wrap_iter_wrap_iter::<*const i8>(b, vector::<*const i8, allocator<*const i8>>::end(ELEMENTS.p()))
            {
                print_str(out, *__wrap_iter::<*const *const i8>::post_inc(&raw mut b, 0).deref());
                if !eq_wrap_iter_wrap_iter::<*const i8>(b, vector::<*const i8, allocator<*const i8>>::end(ELEMENTS.p()))
                {
                    print_str(out, c",".as_ptr());
                }
            }
            let mut b = SetStringString::begin_mut(&raw mut (*this).user_counter_names);
            while tree::ne_tree_const_iterator::<string, __tree_node<string, string>>(
                b,
                SetStringString::end_mut(&raw mut (*this).user_counter_names),
            ) {
                print_str(
                    print_string(
                        print_str(out, c",\"".as_ptr()),
                        __tree_const_iterator::<string, *mut __tree_node<string, string>>::deref::<string>(
                            &__tree_const_iterator::<string, *mut __tree_node<string, string>>::post_inc(&raw mut b, 0),
                        ),
                    ),
                    c"\"".as_ptr(),
                );
            }
            print_str(out, c"\n".as_ptr());
            (*this).printed_header = true;
        } else {
            // check that all the current counters are saved in the name set
            for run in rt::each(
                vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::begin(reports).__i,
                vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::end(reports).__i,
            ) {
                let mut begin = UserCounters::begin(&raw const (*run).counters);
                let end = UserCounters::end(&raw const (*run).counters);
                while ne_tree_const_iterator::<string, Counter, TreeNodeCounter>(begin, end) {
                    'next: {
                        let cnt = MapConstIteratorCounter::deref(&raw const begin);
                        if eq_str(&raw const (*cnt).first, c"bytes_per_second".as_ptr())
                            || eq_str(&raw const (*cnt).first, c"items_per_second".as_ptr())
                        {
                            break 'next;
                        }
                        shl_i8_array::<51>(
                            shl_string(
                                shl_i8_array::<16>(
                                    shl_i8_array::<43>(
                                        get_null_log_instance(),
                                        rt::literal(b"All counters must be present in each run. \0"),
                                    ),
                                    rt::literal(b"Counter named \"\0"),
                                ),
                                &raw const (*cnt).first,
                            ),
                            rt::literal(b"\" was not in a run after being added to the header\0"),
                        );
                    }
                    MapConstIteratorCounter::inc(&raw mut begin);
                }
            }
        }
        // print results for each run
        for run in rt::each(
            vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::begin(reports).__i,
            vector::<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>::end(reports).__i,
        ) {
            Self::print_run_data(this, run);
        }
    }

    pub unsafe fn print_run_data(this: *mut Self, run: *const BenchmarkReporterRun) {
        let out = BenchmarkReporter::get_output_stream(this as *const BenchmarkReporter);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            csv_escape(t_2.p(), {
                BenchmarkReporterRun::benchmark_name(t.p(), run);
                t.live()
            });
            print_str(print_string(out, t_2.live()), c",".as_ptr());
        }
        if !matches!((*run).skipped, Skipped::NotSkipped) {
            print_string(
                out,
                &rt::scoped(string::with_n(
                    vector::<*const i8, allocator<*const i8>>::size(ELEMENTS.p()).wrapping_sub(3),
                    b',' as i8,
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            print_str(
                ostream::shl_bool(
                    ostream::shl_2(out, Some(boolalpha)),
                    matches!((*run).skipped, Skipped::SkippedWithError),
                ),
                c",".as_ptr(),
            );
            {
                rt::temp!(t, string);
                csv_escape(t.p(), &raw const (*run).skip_message);
                print_str(print_string(out, t.live()), c"\n".as_ptr());
            }
            return;
        }
        // Do not print iteration on bigO and RMS report
        if !(*run).report_big_o && !(*run).report_rms {
            ostream::shl_isize(out, (*run).iterations);
        }
        print_str(out, c",".as_ptr());
        if !matches!((*run).run_type, RunType::RT_Aggregate) || matches!((*run).aggregate_unit, StatisticUnit::Time) {
            print_str(ostream::shl_f64(out, BenchmarkReporterRun::get_adjusted_real_time(run)), c",".as_ptr());
            print_str(ostream::shl_f64(out, BenchmarkReporterRun::get_adjusted_cpu_time(run)), c",".as_ptr());
        } else {
            print_str(ostream::shl_f64(out, (*run).real_accumulated_time), c",".as_ptr());
            print_str(ostream::shl_f64(out, (*run).cpu_accumulated_time), c",".as_ptr());
        }
        // Do not print timeLabel on bigO and RMS report
        if (*run).report_big_o {
            {
                rt::temp!(t, string);
                get_big_o_string(t.p(), (*run).complexity);
                print_string(out, t.live());
            }
        } else if !(*run).report_rms && !matches!((*run).aggregate_unit, StatisticUnit::Percentage) {
            print_str(out, get_time_unit_string((*run).time_unit));
        }
        print_str(out, c",".as_ptr());
        if ne_tree_const_iterator::<string, Counter, TreeNodeCounter>(
            UserCounters::find_less::<[i8; 17]>(&raw const (*run).counters, rt::literal(b"bytes_per_second\0")),
            UserCounters::end(&raw const (*run).counters),
        ) {
            ostream::shl_f64(
                out,
                *Counter::to_f64(UserCounters::at_i8::<17>(
                    &raw const (*run).counters,
                    rt::literal(b"bytes_per_second\0"),
                )),
            );
        }
        print_str(out, c",".as_ptr());
        if ne_tree_const_iterator::<string, Counter, TreeNodeCounter>(
            UserCounters::find_less::<[i8; 17]>(&raw const (*run).counters, rt::literal(b"items_per_second\0")),
            UserCounters::end(&raw const (*run).counters),
        ) {
            ostream::shl_f64(
                out,
                *Counter::to_f64(UserCounters::at_i8::<17>(
                    &raw const (*run).counters,
                    rt::literal(b"items_per_second\0"),
                )),
            );
        }
        print_str(out, c",".as_ptr());
        if !string::empty(&raw const (*run).report_label) {
            {
                rt::temp!(t, string);
                csv_escape(t.p(), &raw const (*run).report_label);
                print_string(out, t.live());
            }
        }
        print_str(out, c",,".as_ptr()); // for error_occurred and error_message
        // Print user counters
        let mut begin = SetStringString::begin_mut(&raw mut (*this).user_counter_names);
        let end = SetStringString::end_mut(&raw mut (*this).user_counter_names);
        while tree::ne_tree_const_iterator::<string, __tree_node<string, string>>(begin, end) {
            let ucn =
                __tree_const_iterator::<string, *mut __tree_node<string, string>>::deref::<string>(&raw const begin);
            let it = UserCounters::find(&raw const (*run).counters, ucn);
            if eq_tree_const_iterator::<string, Counter, TreeNodeCounter>(
                it,
                UserCounters::end(&raw const (*run).counters),
            ) {
                print_str(out, c",".as_ptr());
            } else {
                ostream::shl_f64(
                    print_str(out, c",".as_ptr()),
                    *Counter::to_f64(&raw const (*MapConstIteratorCounter::arrow(&raw const it)).second),
                );
            }
            __tree_const_iterator::<string, *mut __tree_node<string, string>>::inc(&raw mut begin);
        }
        print_i8(out, b'\n' as i8);
    }

    pub unsafe fn list(this: *mut Self, benchmarks: *const vector<BenchmarkInstance, allocator<BenchmarkInstance>>) {
        let out = BenchmarkReporter::get_output_stream(this as *const BenchmarkReporter);
        print_str(out, c"name\n".as_ptr());
        for benchmark in rt::each(
            vector::<BenchmarkInstance, allocator<BenchmarkInstance>>::begin(benchmarks).__i,
            vector::<BenchmarkInstance, allocator<BenchmarkInstance>>::end(benchmarks).__i,
        ) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                csv_escape(t_2.p(), {
                    BenchmarkName::str(t.p(), BenchmarkInstance::name(benchmark));
                    t.live()
                });
                print_str(print_string(out, t_2.live()), c"\n".as_ptr());
            }
        }
    }
}
