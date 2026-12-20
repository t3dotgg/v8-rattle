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
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::string::string;
use crate::test_::benchmarks::cpp::copies::lib::__utility::pair::pair_const_string_Counter;
use crate::test_::benchmarks::cpp::copies::lib::__vector::vector::vector_Run;
use crate::test_::benchmarks::cpp::copies::lib::map::{
    UserCounters, __map_const_iterator_8fea, op_ne___map_const_iterator_8fea_ref,
};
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
        UserCounters::clear(&raw mut (*this).prev_counters_);
        BenchmarkReporter::PrintBasicContext(
            BenchmarkReporter::GetErrorStream(this as *const BenchmarkReporter),
            context,
        );
        true
    }

    pub unsafe fn PrintHeader(this: *mut Self, run: *const BenchmarkReporter_Run) {
        let mut str_ = rt::room!(string);
        FormatString(
            &raw mut str_,
            c"%-*s %13s %15s %12s".as_ptr(),
            rt::va!(
                (*this).name_field_width_ as i32,
                c"Benchmark".as_ptr(),
                c"Time".as_ptr(),
                c"CPU".as_ptr(),
                c"Iterations".as_ptr()
            ),
        );
        let _str = rt::guard(&raw mut str_);
        if !UserCounters::empty(&raw const (*run).counters) {
            if ((*this).output_options_ as i32 & Self::OO_Tabular as i32) != 0 {
                let mut begin_1 = UserCounters::begin_const(&raw const (*run).counters);
                let end_1 = UserCounters::end_const(&raw const (*run).counters);
                while op_ne___map_const_iterator_8fea_ref(begin_1, end_1) {
                    let c: *const pair_const_string_Counter = __map_const_iterator_8fea::op_deref(&raw const begin_1);
                    {
                        rt::temp!(t_1, string);
                        FormatString(t_1.p(), c" %10s".as_ptr(), rt::va!(string::c_str(&raw const (*c).first)));
                        string::op_add_assign_string_ref(&raw mut str_, t_1.live())
                    };
                    __map_const_iterator_8fea::op_inc(&raw mut begin_1);
                }
            } else {
                string::op_add_assign_i8_ptr(&raw mut str_, c" UserCounters...".as_ptr());
            }
        }
        let mut line = rt::room!(string);
        string::ctor_0_usize(&raw mut line, string::length(&raw const str_), b'-' as i8, rt::zeroed!(allocator_i8));
        let _line = rt::guard(&raw mut line);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                BenchmarkReporter::GetOutputStream(this as *const BenchmarkReporter),
                                &raw const line,
                            ),
                            c"\n".as_ptr(),
                        ),
                        &raw const str_,
                    ),
                    c"\n".as_ptr(),
                ),
                &raw const line,
            ),
            c"\n".as_ptr(),
        );
    }

    pub unsafe fn ReportRuns(this: *mut Self, reports: *const vector_Run) {
        for run in rt::each(vector_Run::begin_const(reports).__i_, vector_Run::end_const(reports).__i_) {
            // print the header:
            // --- if none was printed yet
            let mut print_header: bool = !(*this).printed_header_;
            // --- or if the format is tabular and this run
            //     has different fields from the prev header
            print_header |= ((*this).output_options_ as i32 & Self::OO_Tabular as i32) != 0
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
        rt::temp!(t_1, string);
        FormatString___va_list_tag_ptr(t_1.p(), fmt, &raw mut args as *mut __va_list_tag);
        op_shl_i8_char_traits_i8_allocator_i8(out, t_1.live())
    };
}

pub unsafe fn FormatTime(ret: *mut string, time: f64) {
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
    if time > 9999999999.0 {
        FormatString(ret, c"%1.4e".as_ptr(), rt::va!(time));
        return;
    }
    FormatString(ret, c"%10.0f".as_ptr(), rt::va!(time));
}

impl ConsoleReporter {
    pub unsafe fn PrintRunData(this: *mut Self, result: *const BenchmarkReporter_Run) {
        let Out: *mut ostream = BenchmarkReporter::GetOutputStream(this as *const BenchmarkReporter);
        let printer: Option<unsafe fn(*mut ostream, LogColor, *const i8, rt::Varargs)> =
            if ((*this).output_options_ as i32 & Self::OO_Color as i32) != 0 {
                Some(ColorPrintf)
            } else {
                Some(IgnoreColorPrint)
            };
        let name_color: LogColor =
            if (*result).report_big_o || (*result).report_rms { COLOR_BLUE } else { COLOR_GREEN };
        {
            rt::temp!(t_1, string);
            rt::known(printer)(
                Out,
                name_color,
                c"%-*s ".as_ptr(),
                rt::va!(
                    (*this).name_field_width_ as i32,
                    string::c_str({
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
                rt::va!(string::c_str(&raw const (*result).skip_message)),
            );
            rt::known(printer)(Out, COLOR_DEFAULT, c"\n".as_ptr(), rt::va!());
            return;
        }
        if SkippedWithMessage == (*result).skipped {
            rt::known(printer)(
                Out,
                COLOR_WHITE,
                c"SKIPPED: '%s'".as_ptr(),
                rt::va!(string::c_str(&raw const (*result).skip_message)),
            );
            rt::known(printer)(Out, COLOR_DEFAULT, c"\n".as_ptr(), rt::va!());
            return;
        }
        let real_time = BenchmarkReporter_Run::GetAdjustedRealTime(result);
        let cpu_time = BenchmarkReporter_Run::GetAdjustedCPUTime(result);
        let mut real_time_str = rt::room!(string);
        FormatTime(&raw mut real_time_str, real_time);
        let _real_time_str = rt::guard(&raw mut real_time_str);
        let mut cpu_time_str = rt::room!(string);
        FormatTime(&raw mut cpu_time_str, cpu_time);
        let _cpu_time_str = rt::guard(&raw mut cpu_time_str);
        if (*result).report_big_o {
            let mut big_o = rt::room!(string);
            GetBigOString(&raw mut big_o, (*result).complexity);
            let _big_o = rt::guard(&raw mut big_o);
            rt::known(printer)(
                Out,
                COLOR_YELLOW,
                c"%10.2f %-4s %10.2f %-4s ".as_ptr(),
                rt::va!(real_time, string::c_str(&raw const big_o), cpu_time, string::c_str(&raw const big_o)),
            );
        } else if (*result).report_rms {
            rt::known(printer)(
                Out,
                COLOR_YELLOW,
                c"%10.0f %-4s %10.0f %-4s ".as_ptr(),
                rt::va!(real_time * 1e02, c"%".as_ptr(), cpu_time * 1e02, c"%".as_ptr()),
            );
        } else if (*result).run_type as i32 != BenchmarkReporter_Run::RT_Aggregate as i32
            || (*result).aggregate_unit as i32 == kTime as i32
        {
            let timeLabel = GetTimeUnitString((*result).time_unit);
            rt::known(printer)(
                Out,
                COLOR_YELLOW,
                c"%s %-4s %s %-4s ".as_ptr(),
                rt::va!(
                    string::c_str(&raw const real_time_str),
                    timeLabel,
                    string::c_str(&raw const cpu_time_str),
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
        let mut begin_1 = UserCounters::begin_const(&raw const (*result).counters);
        let end_1 = UserCounters::end_const(&raw const (*result).counters);
        while op_ne___map_const_iterator_8fea_ref(begin_1, end_1) {
            {
                let c: *const pair_const_string_Counter = __map_const_iterator_8fea::op_deref(&raw const begin_1);
                let cNameLen: usize = string::length(&raw const (*c).first).max(10);
                let mut s = rt::room!(string);
                string::ctor(&raw mut s);
                let _s = rt::guard(&raw mut s);
                let mut unit: *const i8 = rt::EMPTY.as_ptr();
                if (*result).run_type as i32 == BenchmarkReporter_Run::RT_Aggregate as i32
                    && (*result).aggregate_unit as i32 == kPercentage as i32
                {
                    {
                        rt::temp!(t_2, string);
                        StrFormat(t_2.p(), c"%.2f".as_ptr(), rt::va!(100.0 * (*c).second.value));
                        string::__Cr_op_assign_string_ref_7549b(&raw mut s, t_2.live())
                    };
                    unit = c"%".as_ptr();
                } else {
                    {
                        rt::temp!(t_3, string);
                        HumanReadableNumber(
                            t_3.p(),
                            (*c).second.value,
                            (*c).second.oneK,
                            ((*c).second.flags & Counter::kStringifyExponent) != 0,
                        );
                        string::__Cr_op_assign_string_ref_7549b(&raw mut s, t_3.live())
                    };
                    if ((*c).second.flags & Counter::kIsRate) != 0 {
                        unit = if ((*c).second.flags & Counter::kInvert) != 0 { c"s".as_ptr() } else { c"/s".as_ptr() };
                    }
                }
                if ((*this).output_options_ as i32 & Self::OO_Tabular as i32) != 0 {
                    rt::known(printer)(
                        Out,
                        COLOR_DEFAULT,
                        c" %*s%s".as_ptr(),
                        rt::va!(cNameLen.wrapping_sub(rt::strlen(unit)) as i32, string::c_str(&raw const s), unit),
                    );
                } else {
                    rt::known(printer)(
                        Out,
                        COLOR_DEFAULT,
                        c" %s=%s%s".as_ptr(),
                        rt::va!(string::c_str(&raw const (*c).first), string::c_str(&raw const s), unit),
                    );
                }
            }
            __map_const_iterator_8fea::op_inc(&raw mut begin_1);
        }
        if !string::empty(&raw const (*result).report_label) {
            rt::known(printer)(
                Out,
                COLOR_DEFAULT,
                c" %s".as_ptr(),
                rt::va!(string::c_str(&raw const (*result).report_label)),
            );
        }
        rt::known(printer)(Out, COLOR_DEFAULT, c"\n".as_ptr(), rt::va!());
    }
}
