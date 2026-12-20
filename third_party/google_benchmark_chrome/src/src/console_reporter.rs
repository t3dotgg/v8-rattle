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
// From third_party/google_benchmark_chrome/src/src/console_reporter.cc

use crate::builtin::__va_list_tag;
use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_const_iterator_f38d};
use crate::lib::__utility::pair::pair_const_string_Counter;
use crate::lib::__vector::vector::vector_Run;
use crate::lib::map::{UserCounters, __Cr_op_ne_T_T_02a41, __map_const_iterator};
use crate::lib::string::basic_string;
use crate::opaque::__value_type_string_Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkReporter, BenchmarkReporter_Context, BenchmarkReporter_Run, ConsoleReporter, GetTimeUnitString,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{
    SkippedWithError, SkippedWithMessage, kPercentage, kTime,
};
use crate::third_party::google_benchmark_chrome::src::src::colorprint::{
    COLOR_BLUE, COLOR_CYAN, COLOR_DEFAULT, COLOR_GREEN, COLOR_RED, COLOR_WHITE, COLOR_YELLOW, ColorPrintf,
    FormatString, FormatString___va_list_tag_ptr, LogColor,
};
use crate::third_party::google_benchmark_chrome::src::src::complexity::GetBigOString;
use crate::third_party::google_benchmark_chrome::src::src::counter::SameNames;
use crate::third_party::google_benchmark_chrome::src::src::string_util::{HumanReadableNumber, StrFormat};

impl ConsoleReporter {
    pub unsafe fn ReportContext(this: *mut Self, context: *const BenchmarkReporter_Context) -> bool {
        (*this).name_field_width_ = (*context).name_field_width;
        (*this).printed_header_ = false;
        UserCounters::__Cr_clear_91e8d(&raw mut (*this).prev_counters_);
        BenchmarkReporter::PrintBasicContext(
            BenchmarkReporter::GetErrorStream(this as *const BenchmarkReporter),
            context,
        );
        true
    }

    pub unsafe fn PrintHeader(this: *mut Self, run: *const BenchmarkReporter_Run) {
        rt::local!(str_, basic_string<i8>);
        FormatString(
            str_,
            c"%-*s %13s %15s %12s".as_ptr(),
            rt::va!(
                (*this).name_field_width_ as i32,
                c"Benchmark".as_ptr(),
                c"Time".as_ptr(),
                c"CPU".as_ptr(),
                c"Iterations".as_ptr()
            ),
        );
        let _str = rt::guard(str_);
        if !UserCounters::empty(&raw const (*run).counters) {
            if ((*this).output_options_ & Self::OO_Tabular) != 0 {
                let mut begin_1 = UserCounters::begin_const::<
                    __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                >(&raw const (*run).counters);
                let end_1 = UserCounters::end_const::<
                    __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                >(&raw const (*run).counters);
                while __Cr_op_ne_T_T_02a41::<
                    basic_string<i8>,
                    Counter,
                    __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
                >(begin_1, end_1)
                {
                    let c = __map_const_iterator::<__tree_const_iterator_f38d>::__Cr_op_deref_const_ff0ab(
                        &raw const begin_1,
                    );
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        FormatString(
                            t_1.p(),
                            c" %10s".as_ptr(),
                            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*c).first)),
                        );
                        <basic_string<i8>>::op_add_assign_string_ref(str_, t_1.live());
                    }
                    __map_const_iterator::<__tree_const_iterator_f38d>::op_inc(&raw mut begin_1);
                }
            } else {
                <basic_string<i8>>::op_add_assign_i8_ptr(str_, c" UserCounters...".as_ptr());
            }
        }
        rt::local!(line, basic_string<i8>);
        <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
            line,
            <basic_string<i8>>::__Cr_length_const_f9999(str_),
            b'-' as i8,
            rt::zeroed!(allocator<i8>),
        );
        let _line = rt::guard(line);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                BenchmarkReporter::GetOutputStream(this as *const BenchmarkReporter),
                                line,
                            ),
                            c"\n".as_ptr(),
                        ),
                        str_,
                    ),
                    c"\n".as_ptr(),
                ),
                line,
            ),
            c"\n".as_ptr(),
        );
    }

    pub unsafe fn ReportRuns(this: *mut Self, reports: *const vector_Run) {
        for run in rt::each(vector_Run::begin_const(reports).__i_, vector_Run::end_const(reports).__i_) {
            // print the header:
            // --- if none was printed yet
            let mut print_header = !(*this).printed_header_;
            // --- or if the format is tabular and this run
            //     has different fields from the prev header
            print_header |= ((*this).output_options_ & Self::OO_Tabular) != 0
                && !SameNames(&raw const (*run).counters, &raw const (*this).prev_counters_);
            if print_header {
                (*this).printed_header_ = true;
                UserCounters::__Cr_op_assign_UserCounters_ref_52a0f(
                    &raw mut (*this).prev_counters_,
                    &raw const (*run).counters,
                );
                Self::PrintHeader(this, run);
            }
            // As an alternative to printing the headers like this, we could sort
            // the benchmarks by header and then print. But this would require
            // waiting for the full results before printing, or printing twice.
            Self::PrintRunData(this, run);
        }
    }
}

pub unsafe fn IgnoreColorPrint(out: *mut ostream, p2: LogColor, fmt: *const i8, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    {
        rt::temp!(t_1, basic_string<i8>);
        FormatString___va_list_tag_ptr(t_1.p(), fmt, &raw mut args as *mut __va_list_tag);
        op_shl_i8_char_traits_i8_allocator_i8(out, t_1.live());
    }
}

pub unsafe fn FormatTime(ret: *mut basic_string<i8>, time: f64) {
    // For the time columns of the console printer 13 digits are reserved. One of
    // them is a space and max two of them are the time unit (e.g ns). That puts
    // us at 10 digits usable for the number.
    // Align decimal places...
    if time < 1.0 {
        FormatString(ret, c"%10.3f".as_ptr(), rt::va!(time));
        return;
    }
    if time < 10.0 {
        FormatString(ret, c"%10.2f".as_ptr(), rt::va!(time));
        return;
    }
    if time < 100.0 {
        FormatString(ret, c"%10.1f".as_ptr(), rt::va!(time));
        return;
    }
    // Assuming the time is at max 9.9999e+99 and we have 10 digits for the
    // number, we get 10-1(.)-1(e)-1(sign)-2(exponent) = 5 digits to print.
    // max 10 digit number
    if time > 9999999999.0 {
        FormatString(ret, c"%1.4e".as_ptr(), rt::va!(time));
        return;
    }
    FormatString(ret, c"%10.0f".as_ptr(), rt::va!(time));
}

impl ConsoleReporter {
    pub unsafe fn PrintRunData(this: *mut Self, result: *const BenchmarkReporter_Run) {
        let Out = BenchmarkReporter::GetOutputStream(this as *const BenchmarkReporter);
        let printer: Option<unsafe fn(*mut ostream, LogColor, *const i8, rt::Varargs)> =
            if ((*this).output_options_ & Self::OO_Color) != 0 { Some(ColorPrintf) } else { Some(IgnoreColorPrint) };
        let name_color: LogColor =
            if (*result).report_big_o || (*result).report_rms { COLOR_BLUE } else { COLOR_GREEN };
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::known(printer)(
                Out,
                name_color,
                c"%-*s ".as_ptr(),
                rt::va!(
                    (*this).name_field_width_ as i32,
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        BenchmarkReporter_Run::benchmark_name(t_1.p(), result);
                        t_1.live()
                    })
                ),
            );
        }
        if SkippedWithError == (*result).skipped {
            rt::known(printer)(
                Out,
                COLOR_RED,
                c"ERROR OCCURRED: '%s'".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*result).skip_message)),
            );
            rt::known(printer)(Out, COLOR_DEFAULT, c"\n".as_ptr(), rt::va!());
            return;
        }
        if SkippedWithMessage == (*result).skipped {
            rt::known(printer)(
                Out,
                COLOR_WHITE,
                c"SKIPPED: '%s'".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*result).skip_message)),
            );
            rt::known(printer)(Out, COLOR_DEFAULT, c"\n".as_ptr(), rt::va!());
            return;
        }
        let real_time = BenchmarkReporter_Run::GetAdjustedRealTime(result);
        let cpu_time = BenchmarkReporter_Run::GetAdjustedCPUTime(result);
        rt::local!(real_time_str, basic_string<i8>);
        FormatTime(real_time_str, real_time);
        let _real_time_str = rt::guard(real_time_str);
        rt::local!(cpu_time_str, basic_string<i8>);
        FormatTime(cpu_time_str, cpu_time);
        let _cpu_time_str = rt::guard(cpu_time_str);
        if (*result).report_big_o {
            rt::local!(big_o, basic_string<i8>);
            GetBigOString(big_o, (*result).complexity);
            let _big_o = rt::guard(big_o);
            rt::known(printer)(
                Out,
                COLOR_YELLOW,
                c"%10.2f %-4s %10.2f %-4s ".as_ptr(),
                rt::va!(
                    real_time,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(big_o),
                    cpu_time,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(big_o)
                ),
            );
        } else if (*result).report_rms {
            rt::known(printer)(
                Out,
                COLOR_YELLOW,
                c"%10.0f %-4s %10.0f %-4s ".as_ptr(),
                rt::va!(real_time * 1e02, c"%".as_ptr(), cpu_time * 1e02, c"%".as_ptr()),
            );
        } else if (*result).run_type != BenchmarkReporter_Run::RT_Aggregate || (*result).aggregate_unit == kTime {
            let timeLabel = GetTimeUnitString((*result).time_unit);
            rt::known(printer)(
                Out,
                COLOR_YELLOW,
                c"%s %-4s %s %-4s ".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::__Cr_c_str_const_e0295(real_time_str),
                    timeLabel,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(cpu_time_str),
                    timeLabel
                ),
            );
        } else {
            rt::known(printer)(
                Out,
                COLOR_YELLOW,
                c"%10.2f %-4s %10.2f %-4s ".as_ptr(),
                rt::va!(
                    100.0 * (*result).real_accumulated_time,
                    c"%".as_ptr(),
                    100.0 * (*result).cpu_accumulated_time,
                    c"%".as_ptr()
                ),
            );
        }
        if !(*result).report_big_o && !(*result).report_rms {
            rt::known(printer)(Out, COLOR_CYAN, c"%10lld".as_ptr(), rt::va!((*result).iterations));
        }
        let mut begin_1 = UserCounters::begin_const::<
            __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
        >(&raw const (*result).counters);
        let end_1 = UserCounters::end_const::<
            __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
        >(&raw const (*result).counters);
        while __Cr_op_ne_T_T_02a41::<
            basic_string<i8>,
            Counter,
            __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
        >(begin_1, end_1)
        {
            {
                let c =
                    __map_const_iterator::<__tree_const_iterator_f38d>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
                let cNameLen = <basic_string<i8>>::__Cr_length_const_f9999(&raw const (*c).first).max(10);
                rt::local!(s, basic_string<i8>);
                <basic_string<i8>>::ctor(s);
                let _s = rt::guard(s);
                let mut unit: *const i8 = rt::EMPTY.as_ptr();
                if (*result).run_type == BenchmarkReporter_Run::RT_Aggregate && (*result).aggregate_unit == kPercentage
                {
                    {
                        rt::temp!(t_2, basic_string<i8>);
                        StrFormat(t_2.p(), c"%.2f".as_ptr(), rt::va!(100.0 * (*c).second.value));
                        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(s, t_2.live());
                    }
                    unit = c"%".as_ptr();
                } else {
                    {
                        rt::temp!(t_3, basic_string<i8>);
                        HumanReadableNumber(
                            t_3.p(),
                            (*c).second.value,
                            (*c).second.oneK,
                            ((*c).second.flags & Counter::kStringifyExponent) != 0,
                        );
                        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(s, t_3.live());
                    }
                    if ((*c).second.flags & Counter::kIsRate) != 0 {
                        unit = if ((*c).second.flags & Counter::kInvert) != 0 { c"s".as_ptr() } else { c"/s".as_ptr() };
                    }
                }
                if ((*this).output_options_ & Self::OO_Tabular) != 0 {
                    rt::known(printer)(
                        Out,
                        COLOR_DEFAULT,
                        c" %*s%s".as_ptr(),
                        rt::va!(
                            cNameLen.wrapping_sub(rt::strlen(unit)) as i32,
                            <basic_string<i8>>::__Cr_c_str_const_e0295(s),
                            unit
                        ),
                    );
                } else {
                    rt::known(printer)(
                        Out,
                        COLOR_DEFAULT,
                        c" %s=%s%s".as_ptr(),
                        rt::va!(
                            <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*c).first),
                            <basic_string<i8>>::__Cr_c_str_const_e0295(s),
                            unit
                        ),
                    );
                }
            }
            __map_const_iterator::<__tree_const_iterator_f38d>::op_inc(&raw mut begin_1);
        }
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*result).report_label) {
            rt::known(printer)(
                Out,
                COLOR_DEFAULT,
                c" %s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*result).report_label)),
            );
        }
        rt::known(printer)(Out, COLOR_DEFAULT, c"\n".as_ptr(), rt::va!());
    }
}
