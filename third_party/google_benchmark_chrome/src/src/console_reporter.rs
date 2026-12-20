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
use crate::lib::map::{MapCounter, __map_const_iterator, ne_tree_const_iterator};
use crate::lib::memory::{UniquePtrStringValueTypeTreeNodeCounter, allocator};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::string::basic_string;
use crate::lib::tree::{TreeConstIteratorStringValueTypeCounter, __tree_node};
use crate::lib::utility::PairStringBasicStringConstCounter;
use crate::lib::vector::VectorBenchmarkReporterRun;
use crate::opaque::ValueTypeCounter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::{Counter, CounterFlags};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkReporter, BenchmarkReporterContext, BenchmarkReporterRun, ConsoleReporter, OutputOptions, RunType,
    get_time_unit_string,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{Skipped, StatisticUnit};
use crate::third_party::google_benchmark_chrome::src::src::colorprint::{
    LogColor, color_printf_plain, format_string, format_string_with_args,
};
use crate::third_party::google_benchmark_chrome::src::src::complexity::get_big_o_string;
use crate::third_party::google_benchmark_chrome::src::src::counter::same_names;
use crate::third_party::google_benchmark_chrome::src::src::string_util::{human_readable_number, str_format};

impl ConsoleReporter {
    pub unsafe fn report_context(this: *mut Self, context: *const BenchmarkReporterContext) -> bool {
        (*this).name_field_width = (*context).name_field_width;
        (*this).printed_header = false;
        MapCounter::clear_3(&raw mut (*this).prev_counters);
        BenchmarkReporter::print_basic_context(
            BenchmarkReporter::get_error_stream(this as *const BenchmarkReporter),
            context,
        );
        true
    }

    pub unsafe fn print_header(this: *mut Self, run: *const BenchmarkReporterRun) {
        rt::object!(
            basic_string<i8>,
            str_ = format_string(
                c"%-*s %13s %15s %12s".as_ptr(),
                rt::va!(
                    (*this).name_field_width as i32,
                    c"Benchmark".as_ptr(),
                    c"Time".as_ptr(),
                    c"CPU".as_ptr(),
                    c"Iterations".as_ptr()
                )
            )
        );
        if !MapCounter::empty(&raw const (*run).counters) {
            if ((*this).output_options as i32 & OutputOptions::OO_Tabular as i32) != 0 {
                let mut begin = MapCounter::begin_const(&raw const (*run).counters);
                let end = MapCounter::end_const(&raw const (*run).counters);
                while ne_tree_const_iterator::<
                    basic_string<i8>,
                    Counter,
                    __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
                >(begin, end)
                {
                    let c = __map_const_iterator::<TreeConstIteratorStringValueTypeCounter>::deref(&raw const begin);
                    {
                        rt::temp!(t, basic_string<i8>);
                        format_string(
                            t.p(),
                            c" %10s".as_ptr(),
                            rt::va!(<basic_string<i8>>::c_str(&raw const (*c).first)),
                        );
                        <basic_string<i8>>::add_assign(str_, t.live());
                    }
                    __map_const_iterator::<TreeConstIteratorStringValueTypeCounter>::inc(&raw mut begin);
                }
            } else {
                <basic_string<i8>>::add_assign_2(str_, c" UserCounters...".as_ptr());
            }
        }
        rt::object!(
            basic_string<i8>,
            line = <basic_string<i8>>::construct_with_n(
                <basic_string<i8>>::length(str_),
                b'-' as i8,
                rt::zeroed!(allocator<i8>)
            )
        );
        print_str(
            print_string(
                print_str(
                    print_string(
                        print_str(
                            print_string(BenchmarkReporter::get_output_stream(this as *const BenchmarkReporter), line),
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

    pub unsafe fn report_runs(this: *mut Self, reports: *const VectorBenchmarkReporterRun) {
        for run in rt::each(
            VectorBenchmarkReporterRun::begin_const(reports).__i,
            VectorBenchmarkReporterRun::end_const(reports).__i,
        ) {
            // print the header:
            // --- if none was printed yet
            let mut print_header = !(*this).printed_header;
            // --- or if the format is tabular and this run
            //     has different fields from the prev header
            print_header |= ((*this).output_options as i32 & OutputOptions::OO_Tabular as i32) != 0
                && !same_names(&raw const (*run).counters, &raw const (*this).prev_counters);
            if print_header {
                (*this).printed_header = true;
                MapCounter::assign::<UniquePtrStringValueTypeTreeNodeCounter>(
                    &raw mut (*this).prev_counters,
                    &raw const (*run).counters,
                );
                Self::print_header(this, run);
            }
            // As an alternative to printing the headers like this, we could sort
            // the benchmarks by header and then print. But this would require
            // waiting for the full results before printing, or printing twice.
            Self::print_run_data(this, run);
        }
    }
}

pub unsafe fn ignore_color_print(out: *mut basic_ostream, p2: LogColor, fmt: *const i8, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    {
        rt::temp!(t, basic_string<i8>);
        format_string_with_args(t.p(), fmt, &raw mut args as *mut __va_list_tag);
        print_string(out, t.live());
    }
}

pub unsafe fn ignore_color_print_plain(p0: *mut basic_ostream, p1: u32, p2: *const i8, p3: rt::Varargs) {
    ignore_color_print(p0, LogColor::log_color(p1), p2, p3)
}

pub unsafe fn format_time(ret: *mut basic_string<i8>, time: f64) {
    // For the time columns of the console printer 13 digits are reserved. One of
    // them is a space and max two of them are the time unit (e.g ns). That puts
    // us at 10 digits usable for the number.
    // Align decimal places...
    if time < 1.0 {
        format_string(ret, c"%10.3f".as_ptr(), rt::va!(time));
        return;
    }
    if time < 10.0 {
        format_string(ret, c"%10.2f".as_ptr(), rt::va!(time));
        return;
    }
    if time < 100.0 {
        format_string(ret, c"%10.1f".as_ptr(), rt::va!(time));
        return;
    }
    // Assuming the time is at max 9.9999e+99 and we have 10 digits for the
    // number, we get 10-1(.)-1(e)-1(sign)-2(exponent) = 5 digits to print.
    // max 10 digit number
    if time > 9999999999.0 {
        format_string(ret, c"%1.4e".as_ptr(), rt::va!(time));
        return;
    }
    format_string(ret, c"%10.0f".as_ptr(), rt::va!(time));
}

impl ConsoleReporter {
    pub unsafe fn print_run_data(this: *mut Self, result: *const BenchmarkReporterRun) {
        let out = BenchmarkReporter::get_output_stream(this as *const BenchmarkReporter);
        let printer: Option<unsafe fn(*mut basic_ostream, u32, *const i8, rt::Varargs)> =
            if ((*this).output_options as i32 & OutputOptions::OO_Color as i32) != 0 {
                Some(color_printf_plain)
            } else {
                Some(ignore_color_print_plain)
            };
        let name_color: LogColor =
            if (*result).report_big_o || (*result).report_rms { LogColor::COLOR_BLUE } else { LogColor::COLOR_GREEN };
        {
            rt::temp!(t, basic_string<i8>);
            rt::known(printer)(
                out,
                name_color as u32,
                c"%-*s ".as_ptr(),
                rt::va!(
                    (*this).name_field_width as i32,
                    <basic_string<i8>>::c_str({
                        BenchmarkReporterRun::benchmark_name(t.p(), result);
                        t.live()
                    })
                ),
            );
        }
        if matches!((*result).skipped, Skipped::SkippedWithError) {
            rt::known(printer)(
                out,
                LogColor::COLOR_RED as u32,
                c"ERROR OCCURRED: '%s'".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(&raw const (*result).skip_message)),
            );
            rt::known(printer)(out, LogColor::COLOR_DEFAULT as u32, c"\n".as_ptr(), rt::va!());
            return;
        }
        if matches!((*result).skipped, Skipped::SkippedWithMessage) {
            rt::known(printer)(
                out,
                LogColor::COLOR_WHITE as u32,
                c"SKIPPED: '%s'".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(&raw const (*result).skip_message)),
            );
            rt::known(printer)(out, LogColor::COLOR_DEFAULT as u32, c"\n".as_ptr(), rt::va!());
            return;
        }
        let real_time = BenchmarkReporterRun::get_adjusted_real_time(result);
        let cpu_time = BenchmarkReporterRun::get_adjusted_cpu_time(result);
        rt::object!(basic_string<i8>, real_time_str = format_time(real_time));
        rt::object!(basic_string<i8>, cpu_time_str = format_time(cpu_time));
        if (*result).report_big_o {
            rt::object!(basic_string<i8>, big_o = get_big_o_string((*result).complexity));
            rt::known(printer)(
                out,
                LogColor::COLOR_YELLOW as u32,
                c"%10.2f %-4s %10.2f %-4s ".as_ptr(),
                rt::va!(real_time, <basic_string<i8>>::c_str(big_o), cpu_time, <basic_string<i8>>::c_str(big_o)),
            );
        } else if (*result).report_rms {
            rt::known(printer)(
                out,
                LogColor::COLOR_YELLOW as u32,
                c"%10.0f %-4s %10.0f %-4s ".as_ptr(),
                rt::va!(real_time * 1e02, c"%".as_ptr(), cpu_time * 1e02, c"%".as_ptr()),
            );
        } else if !matches!((*result).run_type, RunType::RT_Aggregate)
            || matches!((*result).aggregate_unit, StatisticUnit::Time)
        {
            let time_label = get_time_unit_string((*result).time_unit);
            rt::known(printer)(
                out,
                LogColor::COLOR_YELLOW as u32,
                c"%s %-4s %s %-4s ".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::c_str(real_time_str),
                    time_label,
                    <basic_string<i8>>::c_str(cpu_time_str),
                    time_label
                ),
            );
        } else {
            rt::known(printer)(
                out,
                LogColor::COLOR_YELLOW as u32,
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
            rt::known(printer)(out, LogColor::COLOR_CYAN as u32, c"%10lld".as_ptr(), rt::va!((*result).iterations));
        }
        let mut begin = MapCounter::begin_const(&raw const (*result).counters);
        let end = MapCounter::end_const(&raw const (*result).counters);
        while ne_tree_const_iterator::<
            basic_string<i8>,
            Counter,
            __tree_node<ValueTypeCounter, PairStringBasicStringConstCounter>,
        >(begin, end)
        {
            {
                let c = __map_const_iterator::<TreeConstIteratorStringValueTypeCounter>::deref(&raw const begin);
                let c_name_len = <basic_string<i8>>::length(&raw const (*c).first).max(10);
                rt::object!(basic_string<i8>, s = <basic_string<i8>>::construct());
                let mut unit: *const i8 = rt::EMPTY.as_ptr();
                if matches!((*result).run_type, RunType::RT_Aggregate)
                    && matches!((*result).aggregate_unit, StatisticUnit::Percentage)
                {
                    {
                        rt::temp!(t, basic_string<i8>);
                        str_format(t.p(), c"%.2f".as_ptr(), rt::va!(100.0 * (*c).second.value));
                        <basic_string<i8>>::assign_move(s, t.live());
                    }
                    unit = c"%".as_ptr();
                } else {
                    {
                        rt::temp!(t, basic_string<i8>);
                        human_readable_number(
                            t.p(),
                            (*c).second.value,
                            (*c).second.one_k,
                            ((*c).second.flags as i32 & CounterFlags::StringifyExponent as i32) != 0,
                        );
                        <basic_string<i8>>::assign_move(s, t.live());
                    }
                    if ((*c).second.flags as i32 & CounterFlags::IsRate as i32) != 0 {
                        unit = if ((*c).second.flags as i32 & CounterFlags::Invert as i32) != 0 {
                            c"s".as_ptr()
                        } else {
                            c"/s".as_ptr()
                        };
                    }
                }
                if ((*this).output_options as i32 & OutputOptions::OO_Tabular as i32) != 0 {
                    rt::known(printer)(
                        out,
                        LogColor::COLOR_DEFAULT as u32,
                        c" %*s%s".as_ptr(),
                        rt::va!(c_name_len.wrapping_sub(rt::strlen(unit)) as i32, <basic_string<i8>>::c_str(s), unit),
                    );
                } else {
                    rt::known(printer)(
                        out,
                        LogColor::COLOR_DEFAULT as u32,
                        c" %s=%s%s".as_ptr(),
                        rt::va!(<basic_string<i8>>::c_str(&raw const (*c).first), <basic_string<i8>>::c_str(s), unit),
                    );
                }
            }
            __map_const_iterator::<TreeConstIteratorStringValueTypeCounter>::inc(&raw mut begin);
        }
        if !<basic_string<i8>>::empty(&raw const (*result).report_label) {
            rt::known(printer)(
                out,
                LogColor::COLOR_DEFAULT as u32,
                c" %s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(&raw const (*result).report_label)),
            );
        }
        rt::known(printer)(out, LogColor::COLOR_DEFAULT as u32, c"\n".as_ptr(), rt::va!());
    }
}
