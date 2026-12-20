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
use crate::lib::map::{MapCounter, __map_const_iterator, eq_tree_const_iterator, ne_tree_const_iterator};
use crate::lib::memory::{UniquePtrStringTreeNode, allocator};
use crate::lib::ostream::{basic_ostream, print_i8, print_str, print_string};
use crate::lib::set::SetStringString;
use crate::lib::string::{basic_string, eq_str};
use crate::lib::tree::{
    TreeConstIteratorStringBasicString, TreeConstIteratorStringValueTypeCounter, TreeNodeI8CharTraitsString,
    __tree_node,
};
use crate::lib::utility::PairStringBasicStringConstCounter;
use crate::lib::vector::{VectorBenchmarkInstance, VectorBenchmarkReporterRun, VectorStrAllocator};
use crate::opaque::ValueTypeCounter;
use crate::src::copies::lib::string::add_string_move;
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

pub static ELEMENTS: rt::Late<VectorStrAllocator> = rt::Late::zeroed();

pub unsafe fn start_elements() {
    VectorStrAllocator::construct_from_initializer_list(
        ELEMENTS.start(),
        initializer_list::<*const i8> {
            __begin: &[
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
            ] as *const [*const i8; 10] as *const *const i8,
            __size: 10,
        },
    );
    rt::at_exit!(ELEMENTS.start());
}

pub unsafe fn csv_escape(ret: *mut basic_string<i8>, s: *const basic_string<i8>) {
    rt::object!(basic_string<i8>, tmp = <basic_string<i8>>::construct());
    <basic_string<i8>>::reserve(tmp, <basic_string<i8>>::size(s).wrapping_add(2));
    for c in rt::values(<basic_string<i8>>::begin_const(s).__i, <basic_string<i8>>::end_const(s).__i) {
        match c as u8 {
            b'"' => {
                <basic_string<i8>>::add_assign_2(tmp, c"\"\"".as_ptr());
            }
            _ => {
                <basic_string<i8>>::add_assign_i8(tmp, c);
            }
        }
    }
    {
        rt::temp!(t, basic_string<i8>);
        add(t.p(), b'"' as i8, tmp);
        add_string_move(ret, t.live(), b'"' as i8);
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

    pub unsafe fn report_runs(this: *mut Self, reports: *const VectorBenchmarkReporterRun) {
        let out = BenchmarkReporter::get_output_stream(this as *const BenchmarkReporter);
        if !(*this).printed_header {
            // save the names of all the user counters
            for run in rt::each(
                VectorBenchmarkReporterRun::begin_const(reports).__i,
                VectorBenchmarkReporterRun::end_const(reports).__i,
            ) {
                let mut begin = MapCounter::begin_const(&raw const (*run).counters);
                let end = MapCounter::end_const(&raw const (*run).counters);
                while ne_tree_const_iterator::<
                    basic_string<i8>,
                    Counter,
                    __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
                >(begin, end)
                {
                    'next: {
                        let cnt =
                            __map_const_iterator::<TreeConstIteratorStringValueTypeCounter>::deref(&raw const begin);
                        if eq_str(&raw const (*cnt).first, c"bytes_per_second".as_ptr())
                            || eq_str(&raw const (*cnt).first, c"items_per_second".as_ptr())
                        {
                            break 'next;
                        }
                        SetStringString::insert::<
                            TreeNodeI8CharTraitsString,
                            basic_string<i8>,
                            (),
                            UniquePtrStringTreeNode,
                        >(&raw mut (*this).user_counter_names, &raw const (*cnt).first);
                    }
                    __map_const_iterator::<TreeConstIteratorStringValueTypeCounter>::inc(&raw mut begin);
                }
            }
            // print the header
            let mut b = VectorStrAllocator::begin_const(ELEMENTS.p());
            while !eq_wrap_iter_wrap_iter::<*const i8>(b, VectorStrAllocator::end_const(ELEMENTS.p())) {
                print_str(out, *__wrap_iter::<*const *const i8>::post_inc(&raw mut b, 0).deref());
                if !eq_wrap_iter_wrap_iter::<*const i8>(b, VectorStrAllocator::end_const(ELEMENTS.p())) {
                    print_str(out, c",".as_ptr());
                }
            }
            let mut b = SetStringString::begin(&raw mut (*this).user_counter_names);
            while tree::ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(
                b,
                SetStringString::end(&raw mut (*this).user_counter_names),
            ) {
                print_str(
                    print_string(
                        print_str(out, c",\"".as_ptr()),
                        TreeConstIteratorStringBasicString::deref::<basic_string<i8>>(
                            &TreeConstIteratorStringBasicString::post_inc(&raw mut b, 0),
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
                VectorBenchmarkReporterRun::begin_const(reports).__i,
                VectorBenchmarkReporterRun::end_const(reports).__i,
            ) {
                let mut begin = MapCounter::begin_const(&raw const (*run).counters);
                let end = MapCounter::end_const(&raw const (*run).counters);
                while ne_tree_const_iterator::<
                    basic_string<i8>,
                    Counter,
                    __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
                >(begin, end)
                {
                    'next: {
                        let cnt =
                            __map_const_iterator::<TreeConstIteratorStringValueTypeCounter>::deref(&raw const begin);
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
                    __map_const_iterator::<TreeConstIteratorStringValueTypeCounter>::inc(&raw mut begin);
                }
            }
        }
        // print results for each run
        for run in rt::each(
            VectorBenchmarkReporterRun::begin_const(reports).__i,
            VectorBenchmarkReporterRun::end_const(reports).__i,
        ) {
            Self::print_run_data(this, run);
        }
    }

    pub unsafe fn print_run_data(this: *mut Self, run: *const BenchmarkReporterRun) {
        let out = BenchmarkReporter::get_output_stream(this as *const BenchmarkReporter);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            csv_escape(t_2.p(), {
                BenchmarkReporterRun::benchmark_name(t.p(), run);
                t.live()
            });
            print_str(print_string(out, t_2.live()), c",".as_ptr());
        }
        if !matches!((*run).skipped, Skipped::NotSkipped) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_n(
                    t.p(),
                    VectorStrAllocator::size(ELEMENTS.p()).wrapping_sub(3),
                    b',' as i8,
                    rt::zeroed!(allocator<i8>),
                );
                print_string(out, t.live());
            }
            print_str(
                basic_ostream::shl_bool(
                    basic_ostream::shl_2(out, Some(boolalpha)),
                    matches!((*run).skipped, Skipped::SkippedWithError),
                ),
                c",".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                csv_escape(t.p(), &raw const (*run).skip_message);
                print_str(print_string(out, t.live()), c"\n".as_ptr());
            }
            return;
        }
        // Do not print iteration on bigO and RMS report
        if !(*run).report_big_o && !(*run).report_rms {
            basic_ostream::shl_isize(out, (*run).iterations);
        }
        print_str(out, c",".as_ptr());
        if !matches!((*run).run_type, RunType::RT_Aggregate) || matches!((*run).aggregate_unit, StatisticUnit::Time) {
            print_str(basic_ostream::shl_f64(out, BenchmarkReporterRun::get_adjusted_real_time(run)), c",".as_ptr());
            print_str(basic_ostream::shl_f64(out, BenchmarkReporterRun::get_adjusted_cpu_time(run)), c",".as_ptr());
        } else {
            print_str(basic_ostream::shl_f64(out, (*run).real_accumulated_time), c",".as_ptr());
            print_str(basic_ostream::shl_f64(out, (*run).cpu_accumulated_time), c",".as_ptr());
        }
        // Do not print timeLabel on bigO and RMS report
        if (*run).report_big_o {
            {
                rt::temp!(t, basic_string<i8>);
                get_big_o_string(t.p(), (*run).complexity);
                print_string(out, t.live());
            }
        } else if !(*run).report_rms && !matches!((*run).aggregate_unit, StatisticUnit::Percentage) {
            print_str(out, get_time_unit_string((*run).time_unit));
        }
        print_str(out, c",".as_ptr());
        if ne_tree_const_iterator::<
            basic_string<i8>,
            Counter,
            __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
        >(
            MapCounter::find_const_less::<[i8; 17]>(&raw const (*run).counters, rt::literal(b"bytes_per_second\0")),
            MapCounter::end_const(&raw const (*run).counters),
        ) {
            basic_ostream::shl_f64(
                out,
                *Counter::to_f64(MapCounter::at_i8::<17>(
                    &raw const (*run).counters,
                    rt::literal(b"bytes_per_second\0"),
                )),
            );
        }
        print_str(out, c",".as_ptr());
        if ne_tree_const_iterator::<
            basic_string<i8>,
            Counter,
            __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
        >(
            MapCounter::find_const_less::<[i8; 17]>(&raw const (*run).counters, rt::literal(b"items_per_second\0")),
            MapCounter::end_const(&raw const (*run).counters),
        ) {
            basic_ostream::shl_f64(
                out,
                *Counter::to_f64(MapCounter::at_i8::<17>(
                    &raw const (*run).counters,
                    rt::literal(b"items_per_second\0"),
                )),
            );
        }
        print_str(out, c",".as_ptr());
        if !<basic_string<i8>>::empty(&raw const (*run).report_label) {
            {
                rt::temp!(t, basic_string<i8>);
                csv_escape(t.p(), &raw const (*run).report_label);
                print_string(out, t.live());
            }
        }
        print_str(out, c",,".as_ptr()); // for error_occurred and error_message
        // Print user counters
        let mut begin = SetStringString::begin(&raw mut (*this).user_counter_names);
        let end = SetStringString::end(&raw mut (*this).user_counter_names);
        while tree::ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(begin, end) {
            let ucn = TreeConstIteratorStringBasicString::deref::<basic_string<i8>>(&raw const begin);
            let it = MapCounter::find_const(&raw const (*run).counters, ucn);
            if eq_tree_const_iterator::<
                basic_string<i8>,
                Counter,
                __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
            >(it, MapCounter::end_const(&raw const (*run).counters))
            {
                print_str(out, c",".as_ptr());
            } else {
                basic_ostream::shl_f64(
                    print_str(out, c",".as_ptr()),
                    *Counter::to_f64(
                        &raw const (*__map_const_iterator::<TreeConstIteratorStringValueTypeCounter>::arrow(
                            &raw const it,
                        ))
                        .second,
                    ),
                );
            }
            TreeConstIteratorStringBasicString::inc(&raw mut begin);
        }
        print_i8(out, b'\n' as i8);
    }

    pub unsafe fn list(this: *mut Self, benchmarks: *const VectorBenchmarkInstance) {
        let out = BenchmarkReporter::get_output_stream(this as *const BenchmarkReporter);
        print_str(out, c"name\n".as_ptr());
        for benchmark in rt::each(
            VectorBenchmarkInstance::begin_const(benchmarks).__i,
            VectorBenchmarkInstance::end_const(benchmarks).__i,
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                csv_escape(t_2.p(), {
                    BenchmarkName::str(t.p(), BenchmarkInstance::name(benchmark));
                    t.live()
                });
                print_str(print_string(out, t_2.live()), c"\n".as_ptr());
            }
        }
    }
}
