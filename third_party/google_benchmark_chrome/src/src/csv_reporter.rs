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

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_f38d, __tree_const_iterator_string_3d7e,
    __tree_node_string_void_ptr,
};
use crate::lib::__utility::pair::pair_const_string_Counter;
use crate::lib::__vector::vector::{vector_BenchmarkInstance, vector_Run, vector_const_i8_ptr};
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::boolalpha;
use crate::lib::map::{UserCounters, __Cr_op_eq_T_T_70eaf, __Cr_op_ne_T_T_02a41, __map_const_iterator};
use crate::lib::set::set_string;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8};
use crate::opaque::__value_type_string_Counter;
use crate::src::copies::lib::string::op_add_i8_char_traits_i8_allocator_i8_3759;
use crate::test_::benchmarks::cpp::copies::lib::string::op_add_i8_char_traits_i8_allocator_i8;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkName, BenchmarkReporter, BenchmarkReporter_Context, BenchmarkReporter_Run, CSVReporter, GetTimeUnitString,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{
    SkippedWithError, kPercentage, kTime,
};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::complexity::GetBigOString;
use crate::third_party::google_benchmark_chrome::src::src::log::{GetNullLogInstance, op_shl, op_shl_string};

// File format reference: http://edoceo.com/utilitas/csv-file-format.

pub static elements: rt::Late<vector_const_i8_ptr> = rt::Late::zeroed();

pub unsafe fn start_elements() {
    vector_const_i8_ptr::__Cr_ctor_T_494ed(
        elements.start(),
        initializer_list::<*const i8> {
            __begin_: &[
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
            __size_: 10,
        },
    );
    rt::at_exit!(elements.start());
}

pub unsafe fn CsvEscape(ret: *mut basic_string<i8>, s: *const basic_string<i8>) {
    rt::local!(tmp, basic_string<i8>);
    <basic_string<i8>>::ctor(tmp);
    let _tmp = rt::guard(tmp);
    <basic_string<i8>>::__Cr_reserve_usize_7eeac(tmp, <basic_string<i8>>::__Cr_size_const_a6eef(s).wrapping_add(2));
    for c in
        rt::values(<basic_string<i8>>::__Cr_begin_const_a7072(s).__i_, <basic_string<i8>>::__Cr_end_const_83253(s).__i_)
    {
        match c as u8 {
            b'"' => {
                <basic_string<i8>>::op_add_assign_i8_ptr(tmp, c"\"\"".as_ptr());
            }
            _ => {
                <basic_string<i8>>::op_add_assign(tmp, c);
            }
        }
    }
    {
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8(t_1.p(), b'"' as i8, tmp);
        op_add_i8_char_traits_i8_allocator_i8_3759(ret, t_1.live(), b'"' as i8);
    }
}

impl CSVReporter {
    pub unsafe fn ReportContext(this: *mut Self, context: *const BenchmarkReporter_Context) -> bool {
        BenchmarkReporter::PrintBasicContext(
            BenchmarkReporter::GetErrorStream(this as *const BenchmarkReporter),
            context,
        );
        true
    }

    pub unsafe fn ReportRuns(this: *mut Self, reports: *const vector_Run) {
        let Out = BenchmarkReporter::GetOutputStream(this as *const BenchmarkReporter);
        if !(*this).printed_header_ {
            // save the names of all the user counters
            for run in rt::each(vector_Run::begin_const(reports).__i_, vector_Run::end_const(reports).__i_) {
                let mut begin_2 = UserCounters::begin_const::<
                    __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                >(&raw const (*run).counters);
                let end_2 = UserCounters::end_const::<
                    __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                >(&raw const (*run).counters);
                while __Cr_op_ne_T_T_02a41::<
                    basic_string<i8>,
                    Counter,
                    __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                >(begin_2, end_2)
                {
                    'next: {
                        let cnt = __map_const_iterator::<__tree_const_iterator_f38d>::__Cr_op_deref_const_ff0ab(
                            &raw const begin_2,
                        );
                        if op_eq_i8_char_traits_i8_allocator_i8(&raw const (*cnt).first, c"bytes_per_second".as_ptr())
                            || op_eq_i8_char_traits_i8_allocator_i8(
                                &raw const (*cnt).first,
                                c"items_per_second".as_ptr(),
                            )
                        {
                            break 'next;
                        }
                        set_string::__Cr_insert_string_ref_b454c(
                            &raw mut (*this).user_counter_names_,
                            &raw const (*cnt).first,
                        );
                    }
                    __map_const_iterator::<__tree_const_iterator_f38d>::op_inc(&raw mut begin_2);
                }
            }
            // print the header
            let mut B = vector_const_i8_ptr::begin_const(elements.p());
            while !__Cr_op_eq_T_T_1f82b::<*const i8>(B, vector_const_i8_ptr::end_const(elements.p())) {
                op_shl_char_traits_i8_i8_ptr(
                    Out,
                    *__wrap_iter::<*const *const i8>::__Cr_op_post_inc_i32_051b7(&raw mut B, 0).op_deref(),
                );
                if !__Cr_op_eq_T_T_1f82b::<*const i8>(B, vector_const_i8_ptr::end_const(elements.p())) {
                    op_shl_char_traits_i8_i8_ptr(Out, c",".as_ptr());
                }
            }
            let mut B =
                set_string::__Cr_begin_23251::<__tree_node_string_void_ptr>(&raw mut (*this).user_counter_names_);
            while __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(
                B,
                set_string::__Cr_end_f4c17::<__tree_node_string_void_ptr>(&raw mut (*this).user_counter_names_),
            ) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(Out, c",\"".as_ptr()),
                        __tree_const_iterator_string_3d7e::__Cr_op_deref_const_5e1ef(
                            &__tree_const_iterator_string_3d7e::op_post_inc(&raw mut B, 0),
                        ),
                    ),
                    c"\"".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(Out, c"\n".as_ptr());
            (*this).printed_header_ = true;
        } else {
            // check that all the current counters are saved in the name set
            for run in rt::each(vector_Run::begin_const(reports).__i_, vector_Run::end_const(reports).__i_) {
                let mut begin_4 = UserCounters::begin_const::<
                    __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                >(&raw const (*run).counters);
                let end_4 = UserCounters::end_const::<
                    __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                >(&raw const (*run).counters);
                while __Cr_op_ne_T_T_02a41::<
                    basic_string<i8>,
                    Counter,
                    __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                >(begin_4, end_4)
                {
                    'next: {
                        let cnt = __map_const_iterator::<__tree_const_iterator_f38d>::__Cr_op_deref_const_ff0ab(
                            &raw const begin_4,
                        );
                        if op_eq_i8_char_traits_i8_allocator_i8(&raw const (*cnt).first, c"bytes_per_second".as_ptr())
                            || op_eq_i8_char_traits_i8_allocator_i8(
                                &raw const (*cnt).first,
                                c"items_per_second".as_ptr(),
                            )
                        {
                            break 'next;
                        }
                        op_shl::<51>(
                            op_shl_string(
                                op_shl::<16>(
                                    op_shl::<43>(
                                        GetNullLogInstance(),
                                        c"All counters must be present in each run. ".as_ptr() as *const [i8; 43],
                                    ),
                                    c"Counter named \"".as_ptr() as *const [i8; 16],
                                ),
                                &raw const (*cnt).first,
                            ),
                            c"\" was not in a run after being added to the header".as_ptr() as *const [i8; 51],
                        );
                    }
                    __map_const_iterator::<__tree_const_iterator_f38d>::op_inc(&raw mut begin_4);
                }
            }
        }
        // print results for each run
        for run in rt::each(vector_Run::begin_const(reports).__i_, vector_Run::end_const(reports).__i_) {
            Self::PrintRunData(this, run);
        }
    }

    pub unsafe fn PrintRunData(this: *mut Self, run: *const BenchmarkReporter_Run) {
        let Out = BenchmarkReporter::GetOutputStream(this as *const BenchmarkReporter);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            CsvEscape(t_1.p(), {
                BenchmarkReporter_Run::benchmark_name(t_2.p(), run);
                t_2.live()
            });
            op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(Out, t_1.live()), c",".as_ptr());
        }
        if (*run).skipped != 0 {
            {
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
                    t_3.p(),
                    vector_const_i8_ptr::size(elements.p()).wrapping_sub(3),
                    b',' as i8,
                    rt::zeroed!(allocator<i8>),
                );
                op_shl_i8_char_traits_i8_allocator_i8(Out, t_3.live());
            }
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_bool(
                    ostream::__Cr_op_shl_fn_912af(Out, Some(boolalpha)),
                    SkippedWithError == (*run).skipped,
                ),
                c",".as_ptr(),
            );
            {
                rt::temp!(t_4, basic_string<i8>);
                CsvEscape(t_4.p(), &raw const (*run).skip_message);
                op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(Out, t_4.live()), c"\n".as_ptr());
            }
            return;
        }
        // Do not print iteration on bigO and RMS report
        if !(*run).report_big_o && !(*run).report_rms {
            ostream::op_shl_isize(Out, (*run).iterations);
        }
        op_shl_char_traits_i8_i8_ptr(Out, c",".as_ptr());
        if (*run).run_type != BenchmarkReporter_Run::RT_Aggregate || (*run).aggregate_unit == kTime {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_f64(Out, BenchmarkReporter_Run::GetAdjustedRealTime(run)),
                c",".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_f64(Out, BenchmarkReporter_Run::GetAdjustedCPUTime(run)),
                c",".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(ostream::op_shl_f64(Out, (*run).real_accumulated_time), c",".as_ptr());
            op_shl_char_traits_i8_i8_ptr(ostream::op_shl_f64(Out, (*run).cpu_accumulated_time), c",".as_ptr());
        }
        // Do not print timeLabel on bigO and RMS report
        if (*run).report_big_o {
            {
                rt::temp!(t_5, basic_string<i8>);
                GetBigOString(t_5.p(), (*run).complexity);
                op_shl_i8_char_traits_i8_allocator_i8(Out, t_5.live());
            }
        } else if !(*run).report_rms && (*run).aggregate_unit != kPercentage {
            op_shl_char_traits_i8_i8_ptr(Out, GetTimeUnitString((*run).time_unit));
        }
        op_shl_char_traits_i8_i8_ptr(Out, c",".as_ptr());
        if __Cr_op_ne_T_T_02a41::<
            basic_string<i8>,
            Counter,
            __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
        >(
            UserCounters::__Cr_find_i8_array_less_string_0_i8_array_ref_const_1404_0d122(
                &raw const (*run).counters,
                c"bytes_per_second".as_ptr() as *const [i8; 17],
            ),
            UserCounters::end_const::<__Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>>(
                &raw const (*run).counters,
            ),
        ) {
            ostream::op_shl_f64(
                Out,
                *Counter::to_f64_ref_const(UserCounters::__Cr_at_i8_array_ref_const_1162_4b537::<17>(
                    &raw const (*run).counters,
                    c"bytes_per_second".as_ptr() as *const [i8; 17],
                )),
            );
        }
        op_shl_char_traits_i8_i8_ptr(Out, c",".as_ptr());
        if __Cr_op_ne_T_T_02a41::<
            basic_string<i8>,
            Counter,
            __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
        >(
            UserCounters::__Cr_find_i8_array_less_string_0_i8_array_ref_const_1404_0d122(
                &raw const (*run).counters,
                c"items_per_second".as_ptr() as *const [i8; 17],
            ),
            UserCounters::end_const::<__Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>>(
                &raw const (*run).counters,
            ),
        ) {
            ostream::op_shl_f64(
                Out,
                *Counter::to_f64_ref_const(UserCounters::__Cr_at_i8_array_ref_const_1162_4b537::<17>(
                    &raw const (*run).counters,
                    c"items_per_second".as_ptr() as *const [i8; 17],
                )),
            );
        }
        op_shl_char_traits_i8_i8_ptr(Out, c",".as_ptr());
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*run).report_label) {
            {
                rt::temp!(t_6, basic_string<i8>);
                CsvEscape(t_6.p(), &raw const (*run).report_label);
                op_shl_i8_char_traits_i8_allocator_i8(Out, t_6.live());
            }
        }
        op_shl_char_traits_i8_i8_ptr(Out, c",,".as_ptr()); // for error_occurred and error_message
        // Print user counters
        let mut begin_1 =
            set_string::__Cr_begin_23251::<__tree_node_string_void_ptr>(&raw mut (*this).user_counter_names_);
        let end_1 = set_string::__Cr_end_f4c17::<__tree_node_string_void_ptr>(&raw mut (*this).user_counter_names_);
        while __Cr_op_ne_T_T_76893::<basic_string<i8>, __tree_node_string_void_ptr>(begin_1, end_1) {
            let ucn = __tree_const_iterator_string_3d7e::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            let it = UserCounters::__Cr_find_string_ref_const_053df(&raw const (*run).counters, ucn);
            if __Cr_op_eq_T_T_70eaf::<
                basic_string<i8>,
                Counter,
                __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
            >(
                it,
                UserCounters::end_const::<__Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>>(
                    &raw const (*run).counters,
                ),
            ) {
                op_shl_char_traits_i8_i8_ptr(Out, c",".as_ptr());
            } else {
                ostream::op_shl_f64(
                    op_shl_char_traits_i8_i8_ptr(Out, c",".as_ptr()),
                    *Counter::to_f64_ref_const(
                        &raw const (*__map_const_iterator::<__tree_const_iterator_f38d>::__Cr_op_arrow_const_d574b(
                            &raw const it,
                        ))
                        .second,
                    ),
                );
            }
            __tree_const_iterator_string_3d7e::op_inc(&raw mut begin_1);
        }
        op_shl_char_traits_i8(Out, b'\n' as i8);
    }

    pub unsafe fn List(this: *mut Self, benchmarks: *const vector_BenchmarkInstance) {
        let out = BenchmarkReporter::GetOutputStream(this as *const BenchmarkReporter);
        op_shl_char_traits_i8_i8_ptr(out, c"name\n".as_ptr());
        for benchmark in rt::each(
            vector_BenchmarkInstance::begin_const(benchmarks).__i_,
            vector_BenchmarkInstance::end_const(benchmarks).__i_,
        ) {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                CsvEscape(t_1.p(), {
                    BenchmarkName::str_(t_2.p(), BenchmarkInstance::name(benchmark));
                    t_2.live()
                });
                op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(out, t_1.live()), c"\n".as_ptr());
            }
        }
    }
}
