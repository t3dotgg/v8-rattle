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
use crate::lib::map::ne_tree_const_iterator;
use crate::lib::memory::{allocator, unique_ptr_2};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeCounter, __tree_node_destructor};
use crate::lib::vector::vector;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::CounterFlags;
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
use rt::{Place as _, Ptr, Text as _};

impl ConsoleReporter {
    pub unsafe fn report_context(&self, context: Ptr<BenchmarkReporterContext>) -> bool {
        self.m().name_field_width = context.name_field_width;
        self.m().printed_header = false;
        self.prev_counters.clear();
        BenchmarkReporter::print_basic_context(self.get_error_stream(), context);
        true
    }

    pub unsafe fn print_header(&self, run: Ptr<BenchmarkReporterRun>) {
        rt::object!(
            string,
            str_ = format_string(
                c"%-*s %13s %15s %12s".p(),
                rt::va!(self.name_field_width as i32, c"Benchmark".p(), c"Time".p(), c"CPU".p(), c"Iterations".p())
            )
        );
        if !run.counters.empty() {
            if (self.output_options as i32 & OutputOptions::OO_Tabular as i32) != 0 {
                let begin = run.counters.begin();
                let end = run.counters.end();
                while ne_tree_const_iterator(begin, end) {
                    {
                        let c = begin.deref();
                        rt::object!(string, t = format_string(c" %10s".p(), rt::va!(c.first.c_str())));
                        str_.add_assign(t);
                    }
                    begin.inc();
                }
            } else {
                str_.add_assign_2(c" UserCounters...".p());
            }
        }
        rt::scoped!(string, line = string::with_n(str_.length(), b'-' as i8, rt::zeroed!(allocator<i8>)));
        print_str(
            print_string(
                print_str(
                    print_string(print_str(print_string(self.get_output_stream(), line.p()), c"\n".p()), str_),
                    c"\n".p(),
                ),
                line.p(),
            ),
            c"\n".p(),
        );
    }

    pub unsafe fn report_runs(&self, reports: Ptr<vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>>) {
        for run in rt::each(reports.begin().__i, reports.end().__i) {
            // print the header:
            // --- if none was printed yet
            let mut print_header = !self.printed_header;
            // --- or if the format is tabular and this run
            //     has different fields from the prev header
            print_header |= (self.output_options as i32 & OutputOptions::OO_Tabular as i32) != 0
                && !same_names(run.counters.p(), self.prev_counters.p());
            if print_header {
                self.m().printed_header = true;
                self.prev_counters
                    .assign::<unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>>(
                        run.counters.p(),
                    );
                self.print_header(run);
            }
            // As an alternative to printing the headers like this, we could sort
            // the benchmarks by header and then print. But this would require
            // waiting for the full results before printing, or printing twice.
            self.print_run_data(run);
        }
    }
}

pub unsafe fn ignore_color_print(out: Ptr<ostream>, p2: LogColor, fmt: Ptr<i8>, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(args.p().cast::<rt::VaList>(), va_);
    rt::object!(string, t = format_string_with_args(fmt, args.p().cast()));
    print_string(out, t);
}

pub unsafe fn ignore_color_print_plain(p0: *mut ostream, p1: u32, p2: *const i8, p3: rt::Varargs) {
    ignore_color_print(Ptr::new(p0), LogColor::from_raw(p1), Ptr::new(p2), p3)
}

pub unsafe fn format_time(ret: Ptr<string>, time: f64) {
    // For the time columns of the console printer 13 digits are reserved. One of
    // them is a space and max two of them are the time unit (e.g ns). That puts
    // us at 10 digits usable for the number.
    // Align decimal places...
    if time < 1.0 {
        format_string(ret, c"%10.3f".p(), rt::va!(time));
        return;
    }
    if time < 10.0 {
        format_string(ret, c"%10.2f".p(), rt::va!(time));
        return;
    }
    if time < 100.0 {
        format_string(ret, c"%10.1f".p(), rt::va!(time));
        return;
    }
    // Assuming the time is at max 9.9999e+99 and we have 10 digits for the
    // number, we get 10-1(.)-1(e)-1(sign)-2(exponent) = 5 digits to print.
    // max 10 digit number
    if time > 9999999999.0 {
        format_string(ret, c"%1.4e".p(), rt::va!(time));
        return;
    }
    format_string(ret, c"%10.0f".p(), rt::va!(time));
}

impl ConsoleReporter {
    pub unsafe fn print_run_data(&self, result: Ptr<BenchmarkReporterRun>) {
        let out = self.get_output_stream();
        let printer: Option<unsafe fn(*mut ostream, u32, *const i8, rt::Varargs)> =
            if (self.output_options as i32 & OutputOptions::OO_Color as i32) != 0 {
                Some(color_printf_plain)
            } else {
                Some(ignore_color_print_plain)
            };
        let name_color: LogColor =
            if result.report_big_o || result.report_rms { LogColor::COLOR_BLUE } else { LogColor::COLOR_GREEN };
        {
            let a = rt::known(printer);
            let name_field_width = self.name_field_width as i32;
            rt::object!(string, t = result.benchmark_name());
            a(out.raw(), name_color as u32, c"%-*s ".as_ptr(), rt::va!(name_field_width, t.c_str()));
        }
        if matches!(result.skipped, Skipped::SkippedWithError) {
            rt::known(printer)(
                out.raw(),
                LogColor::COLOR_RED as u32,
                c"ERROR OCCURRED: '%s'".as_ptr(),
                rt::va!(result.skip_message.c_str()),
            );
            rt::known(printer)(out.raw(), LogColor::COLOR_DEFAULT as u32, c"\n".as_ptr(), rt::va!());
            return;
        }
        if matches!(result.skipped, Skipped::SkippedWithMessage) {
            rt::known(printer)(
                out.raw(),
                LogColor::COLOR_WHITE as u32,
                c"SKIPPED: '%s'".as_ptr(),
                rt::va!(result.skip_message.c_str()),
            );
            rt::known(printer)(out.raw(), LogColor::COLOR_DEFAULT as u32, c"\n".as_ptr(), rt::va!());
            return;
        }
        let real_time = result.get_adjusted_real_time();
        let cpu_time = result.get_adjusted_cpu_time();
        rt::object!(string, real_time_str = format_time(real_time));
        rt::object!(string, cpu_time_str = format_time(cpu_time));
        if result.report_big_o {
            rt::object!(string, big_o = get_big_o_string(result.complexity));
            rt::known(printer)(
                out.raw(),
                LogColor::COLOR_YELLOW as u32,
                c"%10.2f %-4s %10.2f %-4s ".as_ptr(),
                rt::va!(real_time, big_o.c_str(), cpu_time, big_o.c_str()),
            );
        } else if result.report_rms {
            rt::known(printer)(
                out.raw(),
                LogColor::COLOR_YELLOW as u32,
                c"%10.0f %-4s %10.0f %-4s ".as_ptr(),
                rt::va!(real_time * 1e02, c"%".p(), cpu_time * 1e02, c"%".p()),
            );
        } else if !matches!(result.run_type, RunType::RT_Aggregate)
            || matches!(result.aggregate_unit, StatisticUnit::Time)
        {
            let time_label = get_time_unit_string(result.time_unit);
            rt::known(printer)(
                out.raw(),
                LogColor::COLOR_YELLOW as u32,
                c"%s %-4s %s %-4s ".as_ptr(),
                rt::va!(real_time_str.c_str(), time_label, cpu_time_str.c_str(), time_label),
            );
        } else {
            rt::known(printer)(
                out.raw(),
                LogColor::COLOR_YELLOW as u32,
                c"%10.2f %-4s %10.2f %-4s ".as_ptr(),
                rt::va!(100.0 * result.real_accumulated_time, c"%".p(), 100.0 * result.cpu_accumulated_time, c"%".p()),
            );
        }
        if !result.report_big_o && !result.report_rms {
            rt::known(printer)(out.raw(), LogColor::COLOR_CYAN as u32, c"%10lld".as_ptr(), rt::va!(result.iterations));
        }
        let begin = result.counters.begin();
        let end = result.counters.end();
        while ne_tree_const_iterator(begin, end) {
            {
                let c = begin.deref();
                let c_name_len = c.first.length().max(10);
                rt::scoped!(string, s = string::new());
                let mut unit = Ptr::new(rt::EMPTY.as_ptr());
                if matches!(result.run_type, RunType::RT_Aggregate)
                    && matches!(result.aggregate_unit, StatisticUnit::Percentage)
                {
                    {
                        rt::object!(string, t = str_format(c"%.2f".p(), rt::va!(100.0 * c.second.value)));
                        s.assign_move(t);
                    }
                    unit = c"%".p();
                } else {
                    {
                        rt::object!(
                            string,
                            t = human_readable_number(
                                c.second.value,
                                c.second.one_k,
                                (c.second.flags as i32 & CounterFlags::StringifyExponent as i32) != 0
                            )
                        );
                        s.assign_move(t);
                    }
                    if (c.second.flags as i32 & CounterFlags::IsRate as i32) != 0 {
                        unit = if (c.second.flags as i32 & CounterFlags::Invert as i32) != 0 {
                            c"s".p()
                        } else {
                            c"/s".p()
                        };
                    }
                }
                if (self.output_options as i32 & OutputOptions::OO_Tabular as i32) != 0 {
                    rt::known(printer)(
                        out.raw(),
                        LogColor::COLOR_DEFAULT as u32,
                        c" %*s%s".as_ptr(),
                        rt::va!(c_name_len.wrapping_sub(rt::strlen(unit)) as i32, s.c_str(), unit),
                    );
                } else {
                    rt::known(printer)(
                        out.raw(),
                        LogColor::COLOR_DEFAULT as u32,
                        c" %s=%s%s".as_ptr(),
                        rt::va!(c.first.c_str(), s.c_str(), unit),
                    );
                }
            }
            begin.inc();
        }
        if !result.report_label.empty() {
            rt::known(printer)(
                out.raw(),
                LogColor::COLOR_DEFAULT as u32,
                c" %s".as_ptr(),
                rt::va!(result.report_label.c_str()),
            );
        }
        rt::known(printer)(out.raw(), LogColor::COLOR_DEFAULT as u32, c"\n".as_ptr(), rt::va!());
    }
}
