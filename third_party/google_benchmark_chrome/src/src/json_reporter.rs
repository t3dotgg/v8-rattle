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
// From third_party/google_benchmark_chrome/src/src/json_reporter.cc

use crate::lib::iomanip::{print___iom_t5, setprecision_2};
use crate::lib::ios::scientific_plain;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::map::{ne, ne_tree_const_iterator};
use crate::lib::math::{isinf_f64, isnan_f64};
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_i8, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::managers::MemoryManager;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkReporterContext, BenchmarkReporterRun, JSONReporter, RunType, get_time_unit_string,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{Skipped, StatisticUnit};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::{CPUInfoScaling, SystemInfoASLR};
use crate::third_party::google_benchmark_chrome::src::src::benchmark::{get_benchmark_version, get_global_context};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::complexity::get_big_o_string;
use crate::third_party::google_benchmark_chrome::src::src::reporter::EXECUTABLE_NAME;
use crate::third_party::google_benchmark_chrome::src::src::string_util::str_format;
use crate::third_party::google_benchmark_chrome::src::src::timers::local_date_time_string;
use crate::third_party::libc__::src::src::string::to_string_isize;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn str_escape(ret: Ptr<string>, s: Ptr<string>) {
    *ret.m() = string::new();
    let _tmp = rt::guard(ret);
    ret.reserve(s.size());
    for c in rt::values(s.begin().__i, s.end().__i) {
        match c as u8 {
            8 => {
                ret.add_assign_2(c"\\b".p());
            }
            12 => {
                ret.add_assign_2(c"\\f".p());
            }
            b'\n' => {
                ret.add_assign_2(c"\\n".p());
            }
            b'\r' => {
                ret.add_assign_2(c"\\r".p());
            }
            b'\t' => {
                ret.add_assign_2(c"\\t".p());
            }
            b'\\' => {
                ret.add_assign_2(c"\\\\".p());
            }
            b'"' => {
                ret.add_assign_2(c"\\\"".p());
            }
            _ => {
                ret.add_assign_i8(c);
            }
        }
    }
    core::mem::forget(_tmp);
}

pub unsafe fn format_kv(ret: Ptr<string>, key: Ptr<string>, value: Ptr<string>) {
    rt::object!(string, t = str_escape(key));
    let a = t.c_str();
    rt::object!(string, t_2 = str_escape(value));
    str_format(ret, c"\"%s\": \"%s\"".p(), rt::va!(a, t_2.c_str()));
}

pub unsafe fn format_kv_str(ret: Ptr<string>, key: Ptr<string>, value: Ptr<i8>) {
    rt::object!(string, t = str_escape(key));
    let a = t.c_str();
    rt::scoped!(string, t_3 = string::with_value(value, rt::zeroed!(allocator<i8>)));
    rt::object!(string, t_2 = str_escape(t_3.p()));
    str_format(ret, c"\"%s\": \"%s\"".p(), rt::va!(a, t_2.c_str()));
}

pub unsafe fn format_kv_bool(ret: Ptr<string>, key: Ptr<string>, value: bool) {
    rt::object!(string, t = str_escape(key));
    str_format(ret, c"\"%s\": %s".p(), rt::va!(t.c_str(), if value { c"true".p() } else { c"false".p() }));
}

pub unsafe fn format_kv_isize(ret: Ptr<string>, key: Ptr<string>, value: isize) {
    rt::object!(ss = stringstream::construct());
    // We really want to just dump the integer as-is,
    // without the system locale interfering.
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        print_string(
            print_str(
                print_string(print_i8(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), b'"' as i8), {
                    str_escape(t.p(), key);
                    t.live()
                }),
                c"\": ".p(),
            ),
            {
                to_string_isize(t_2.p().raw(), value);
                t_2.live()
            },
        );
    }
    ss.str(ret);
}

pub unsafe fn format_kv_i32(ret: Ptr<string>, key: Ptr<string>, value: i32) {
    format_kv_isize(ret, key, value as isize);
}

pub unsafe fn format_kv_f64(ret: Ptr<string>, key: Ptr<string>, value: f64) {
    rt::object!(ss = stringstream::construct());
    {
        rt::temp!(t, string);
        print_str(
            print_string(print_i8(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), b'"' as i8), {
                str_escape(t.p(), key);
                t.live()
            }),
            c"\": ".p(),
        );
    }
    if isnan_f64(value) {
        print_str(
            print_str(
                ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                if value < 0.0 { c"-".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
            ),
            c"NaN".p(),
        );
    } else if isinf_f64(value) {
        print_str(
            print_str(
                ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                if value < 0.0 { c"-".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
            ),
            c"Infinity".p(),
        );
    } else {
        let max_digits10: i32 = 17;
        let max_fractional_digits10 = max_digits10.wrapping_sub(1);
        print___iom_t5(
            ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_2(Some(scientific_plain)),
            setprecision_2(max_fractional_digits10),
        )
        .shl_f64(value);
    }
    ss.str(ret);
}

pub unsafe fn round_double(v: f64) -> isize { rt::math::lround(v) as isize }

impl JSONReporter {
    pub unsafe fn report_context(&self, context: Ptr<BenchmarkReporterContext>) -> bool {
        let out = self.get_output_stream();
        print_str(out, c"{\n".p());
        rt::scoped!(string, inner_indent = string::with_n(2, b' ' as i8, rt::zeroed!(allocator<i8>)));
        // Open context block and print context information.
        print_str(print_string(out, inner_indent.p()), c"\"context\": {\n".p());
        rt::scoped!(string, indent = string::with_n(4, b' ' as i8, rt::zeroed!(allocator<i8>)));
        rt::object!(string, walltime_value = local_date_time_string());
        {
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"date".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_kv(t.p(), walltime_value));
            print_str(print_string(a, t_2), c",\n".p());
        }
        {
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"host_name".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_kv(t.p(), context.sys_info.name.p()));
            print_str(print_string(a, t_2), c",\n".p());
        }
        if !(*EXECUTABLE_NAME.p()).is_null() {
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"executable".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_kv_str(t.p(), *EXECUTABLE_NAME.p()));
            print_str(print_string(a, t_2), c",\n".p());
        }
        let info = context.cpu_info;
        {
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"num_cpus".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_kv_isize(t.p(), info.num_cpus as isize));
            print_str(print_string(a, t_2), c",\n".p());
        }
        {
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"mhz_per_cpu".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_kv_isize(t.p(), round_double(info.cycles_per_second / 1000000.0)));
            print_str(print_string(a, t_2), c",\n".p());
        }
        if !matches!(info.scaling, CPUInfoScaling::UNKNOWN) {
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"cpu_scaling_enabled".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_kv_bool(t.p(), matches!(info.scaling, CPUInfoScaling::ENABLED)));
            print_str(print_string(a, t_2), c",\n".p());
        }
        let sysinfo = context.sys_info;
        if !matches!(sysinfo.aslr_status, SystemInfoASLR::UNKNOWN) {
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"aslr_enabled".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_kv_bool(t.p(), matches!(sysinfo.aslr_status, SystemInfoASLR::ENABLED)));
            print_str(print_string(a, t_2), c",\n".p());
        }
        print_str(print_string(out, indent.p()), c"\"caches\": [\n".p());
        indent.assign_move(Ptr::to(&mut rt::scoped(string::with_n(6, b' ' as i8, rt::zeroed!(allocator<i8>))).0));
        rt::scoped!(string, cache_indent = string::with_n(8, b' ' as i8, rt::zeroed!(allocator<i8>)));
        let mut i: usize = 0;
        while i < info.caches.size() {
            let ci = info.caches.index(i);
            print_str(print_string(out, indent.p()), c"{\n".p());
            {
                let a = print_string(out, cache_indent.p());
                rt::scoped!(string, t = string::with_value(c"type".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = format_kv(t.p(), ci.type_.p()));
                print_str(print_string(a, t_2), c",\n".p());
            }
            {
                let a = print_string(out, cache_indent.p());
                rt::scoped!(string, t = string::with_value(c"level".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = format_kv_isize(t.p(), ci.level_ as isize));
                print_str(print_string(a, t_2), c",\n".p());
            }
            {
                let a = print_string(out, cache_indent.p());
                rt::scoped!(string, t = string::with_value(c"size".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = format_kv_isize(t.p(), ci.size as isize));
                print_str(print_string(a, t_2), c",\n".p());
            }
            {
                let a = print_string(out, cache_indent.p());
                rt::scoped!(string, t = string::with_value(c"num_sharing".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = format_kv_isize(t.p(), ci.num_sharing as isize));
                print_str(print_string(a, t_2), c"\n".p());
            }
            print_str(print_string(out, indent.p()), c"}".p());
            if i != info.caches.size().wrapping_sub(1) {
                print_str(out, c",".p());
            }
            print_str(out, c"\n".p());
            i += 1;
        }
        indent.assign_move(Ptr::to(&mut rt::scoped(string::with_n(4, b' ' as i8, rt::zeroed!(allocator<i8>))).0));
        print_str(print_string(out, indent.p()), c"],\n".p());
        print_str(print_string(out, indent.p()), c"\"load_avg\": [".p());
        let it = info.load_avg.begin();
        while !eq_wrap_iter(it, info.load_avg.end()) {
            out.shl_f64(*it.post_inc(0).deref());
            if !eq_wrap_iter(it, info.load_avg.end()) {
                print_str(out, c",".p());
            }
        }
        print_str(out, c"],\n".p());
        {
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"library_version".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = get_benchmark_version());
            rt::object!(string, t_3 = format_kv(t.p(), t_2));
            print_string(a, t_3);
        }
        print_str(out, c",\n".p());
        {
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"library_build_type".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_kv_str(t.p(), BUILD_TYPE.p().cast()));
            print_string(a, t_2);
        }
        print_str(out, c",\n".p());
        // NOTE: our json schema is not strictly tied to the library version!
        {
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"json_schema_version".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_kv_i32(t.p(), 1));
            print_string(a, t_2);
        }
        let global_context = *get_global_context();
        if !global_context.is_null() {
            let begin = global_context.begin_mut_3();
            let end = global_context.end_mut_2();
            while ne(begin, end) {
                {
                    let kv = begin.deref();
                    print_str(out, c",\n".p());
                    let a = print_string(out, indent.p());
                    rt::object!(string, t = format_kv(kv.first.p(), kv.second.p()));
                    print_string(a, t);
                }
                begin.inc();
            }
        }
        print_str(out, c"\n".p());
        // Close context block and open the list of benchmarks.
        print_str(print_string(out, inner_indent.p()), c"},\n".p());
        print_str(print_string(out, inner_indent.p()), c"\"benchmarks\": [\n".p());
        true
    }
}

pub static BUILD_TYPE: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"release"));

impl JSONReporter {
    pub unsafe fn report_runs(&self, reports: Ptr<vector<BenchmarkReporterRun, allocator<BenchmarkReporterRun>>>) {
        if reports.empty() {
            return;
        }
        rt::scoped!(string, indent = string::with_n(4, b' ' as i8, rt::zeroed!(allocator<i8>)));
        let out = self.get_output_stream();
        if !self.first_report {
            print_str(out, c",\n".p());
        }
        self.m().first_report = false;
        let it = reports.begin();
        while !eq_wrap_iter(it, reports.end()) {
            print_str(print_string(out, indent.p()), c"{\n".p());
            self.print_run_data(it.deref());
            print_i8(print_string(out, indent.p()), b'}' as i8);
            let it_cp = it;
            let p = it_cp.inc();
            let a = reports.end();
            if !eq_wrap_iter(*p, a) {
                print_str(out, c",\n".p());
            }
            it.inc();
        }
    }

    pub unsafe fn finalize(&self) {
        // Close the list of benchmarks and the top level object.
        print_str(self.get_output_stream(), c"\n  ]\n}\n".p());
    }

    pub unsafe fn print_run_data(&self, run: Ptr<BenchmarkReporterRun>) {
        rt::scoped!(string, indent = string::with_n(6, b' ' as i8, rt::zeroed!(allocator<i8>)));
        let out = self.get_output_stream();
        {
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"name".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = run.benchmark_name());
            rt::object!(string, t_3 = format_kv(t.p(), t_2));
            print_str(print_string(a, t_3), c",\n".p());
        }
        {
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"family_index".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_kv_isize(t.p(), run.family_index));
            print_str(print_string(a, t_2), c",\n".p());
        }
        {
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"per_family_instance_index".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_kv_isize(t.p(), run.per_family_instance_index));
            print_str(print_string(a, t_2), c",\n".p());
        }
        {
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"run_name".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = run.run_name.str());
            rt::object!(string, t_3 = format_kv(t.p(), t_2));
            print_str(print_string(a, t_3), c",\n".p());
        }
        {
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"run_type".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(
                string,
                t_2 = format_kv_str(
                    t.p(),
                    match run.run_type {
                        RunType::RT_Iteration => c"iteration".p(),
                        RunType::RT_Aggregate => c"aggregate".p(),
                    }
                )
            );
            print_str(print_string(a, t_2), c",\n".p());
        }
        {
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"repetitions".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_kv_isize(t.p(), run.repetitions));
            print_str(print_string(a, t_2), c",\n".p());
        }
        if !matches!(run.run_type, RunType::RT_Aggregate) {
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"repetition_index".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_kv_isize(t.p(), run.repetition_index));
            print_str(print_string(a, t_2), c",\n".p());
        }
        {
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"threads".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_kv_isize(t.p(), run.threads));
            print_str(print_string(a, t_2), c",\n".p());
        }
        if matches!(run.run_type, RunType::RT_Aggregate) {
            {
                let a = print_string(out, indent.p());
                rt::scoped!(string, t = string::with_value(c"aggregate_name".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = format_kv(t.p(), run.aggregate_name.p()));
                print_str(print_string(a, t_2), c",\n".p());
            }
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"aggregate_unit".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(
                string,
                t_2 = format_kv_str(
                    t.p(),
                    match run.aggregate_unit {
                        StatisticUnit::Time => c"time".p(),
                        StatisticUnit::Percentage => c"percentage".p(),
                    }
                )
            );
            print_str(print_string(a, t_2), c",\n".p());
        }
        if matches!(run.skipped, Skipped::SkippedWithError) {
            {
                let a = print_string(out, indent.p());
                rt::scoped!(string, t = string::with_value(c"error_occurred".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = format_kv_bool(t.p(), true));
                print_str(print_string(a, t_2), c",\n".p());
            }
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"error_message".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_kv(t.p(), run.skip_message.p()));
            print_str(print_string(a, t_2), c",\n".p());
        } else if matches!(run.skipped, Skipped::SkippedWithMessage) {
            {
                let a = print_string(out, indent.p());
                rt::scoped!(string, t = string::with_value(c"skipped".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = format_kv_bool(t.p(), true));
                print_str(print_string(a, t_2), c",\n".p());
            }
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"skip_message".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_kv(t.p(), run.skip_message.p()));
            print_str(print_string(a, t_2), c",\n".p());
        }
        if !run.report_big_o && !run.report_rms {
            {
                let a = print_string(out, indent.p());
                rt::scoped!(string, t = string::with_value(c"iterations".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = format_kv_isize(t.p(), run.iterations));
                print_str(print_string(a, t_2), c",\n".p());
            }
            if !matches!(run.run_type, RunType::RT_Aggregate) || matches!(run.aggregate_unit, StatisticUnit::Time) {
                {
                    let a = print_string(out, indent.p());
                    rt::scoped!(string, t = string::with_value(c"real_time".p(), rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_2 = format_kv_f64(t.p(), run.get_adjusted_real_time()));
                    print_str(print_string(a, t_2), c",\n".p());
                }
                let a = print_string(out, indent.p());
                rt::scoped!(string, t = string::with_value(c"cpu_time".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = format_kv_f64(t.p(), run.get_adjusted_cpu_time()));
                print_string(a, t_2);
            } else {
                {
                    let a = print_string(out, indent.p());
                    rt::scoped!(string, t = string::with_value(c"real_time".p(), rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_2 = format_kv_f64(t.p(), run.real_accumulated_time));
                    print_str(print_string(a, t_2), c",\n".p());
                }
                let a = print_string(out, indent.p());
                rt::scoped!(string, t = string::with_value(c"cpu_time".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = format_kv_f64(t.p(), run.cpu_accumulated_time));
                print_string(a, t_2);
            }
            let a = print_string(print_str(out, c",\n".p()), indent.p());
            rt::scoped!(string, t = string::with_value(c"time_unit".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_kv_str(t.p(), get_time_unit_string(run.time_unit)));
            print_string(a, t_2);
        } else if run.report_big_o {
            {
                let a = print_string(out, indent.p());
                rt::scoped!(string, t = string::with_value(c"cpu_coefficient".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = format_kv_f64(t.p(), run.get_adjusted_cpu_time()));
                print_str(print_string(a, t_2), c",\n".p());
            }
            {
                let a = print_string(out, indent.p());
                rt::scoped!(string, t = string::with_value(c"real_coefficient".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = format_kv_f64(t.p(), run.get_adjusted_real_time()));
                print_str(print_string(a, t_2), c",\n".p());
            }
            {
                let a = print_string(out, indent.p());
                rt::scoped!(string, t = string::with_value(c"big_o".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = get_big_o_string(run.complexity));
                rt::object!(string, t_3 = format_kv(t.p(), t_2));
                print_str(print_string(a, t_3), c",\n".p());
            }
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"time_unit".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_kv_str(t.p(), get_time_unit_string(run.time_unit)));
            print_string(a, t_2);
        } else if run.report_rms {
            let a = print_string(out, indent.p());
            rt::scoped!(string, t = string::with_value(c"rms".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_kv_f64(t.p(), run.get_adjusted_cpu_time()));
            print_string(a, t_2);
        }
        let begin = run.counters.begin();
        let end = run.counters.end();
        while ne_tree_const_iterator(begin, end) {
            {
                let c = begin.deref();
                let a = print_string(print_str(out, c",\n".p()), indent.p());
                rt::object!(string, t = format_kv_f64(c.first.p(), *c.second.to_f64()));
                print_string(a, t);
            }
            begin.inc();
        }
        if run.memory_result.memory_iterations > 0 {
            let memory_result = run.memory_result.p();
            {
                let a = print_string(print_str(out, c",\n".p()), indent.p());
                rt::scoped!(string, t = string::with_value(c"allocs_per_iter".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = format_kv_f64(t.p(), run.allocs_per_iter));
                print_string(a, t_2);
            }
            {
                let a = print_string(print_str(out, c",\n".p()), indent.p());
                rt::scoped!(string, t = string::with_value(c"max_bytes_used".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = format_kv_isize(t.p(), memory_result.max_bytes_used));
                print_string(a, t_2);
            }
            let indent = indent.p();
            let report_if_present = move |label: Ptr<string>, val: isize| {
                if val != MemoryManager::TOMBSTONE_VALUE {
                    let a = print_string(print_str(out, c",\n".p()), indent);
                    rt::object!(string, t = format_kv_isize(label, val));
                    print_string(a, t);
                }
            };
            report_if_present(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"total_allocated_bytes".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                memory_result.total_allocated_bytes,
            );
            report_if_present(
                Ptr::to(&mut rt::scoped(string::with_value(c"net_heap_growth".p(), rt::zeroed!(allocator<i8>))).0),
                memory_result.net_heap_growth,
            );
        }
        if !run.report_label.empty() {
            let a = print_string(print_str(out, c",\n".p()), indent.p());
            rt::scoped!(string, t = string::with_value(c"label".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = format_kv(t.p(), run.report_label.p()));
            print_string(a, t_2);
        }
        print_i8(out, b'\n' as i8);
    }

    pub unsafe fn list(&self, benchmarks: Ptr<vector<BenchmarkInstance, allocator<BenchmarkInstance>>>) {
        let out = self.get_output_stream();
        rt::scoped!(string, inner_indent = string::with_n(2, b' ' as i8, rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, indent = string::with_n(4, b' ' as i8, rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, entry_indent = string::with_n(6, b' ' as i8, rt::zeroed!(allocator<i8>)));
        // Mirror the structure of the regular output so that consumers can read
        // the names from the same "benchmarks" array in both modes.
        print_str(print_string(print_str(out, c"{\n".p()), inner_indent.p()), c"\"benchmarks\": [".p());
        let mut first = true;
        for benchmark in rt::each(benchmarks.begin().__i, benchmarks.end().__i) {
            print_str(print_string(print_str(out, if first { c"\n".p() } else { c",\n".p() }), indent.p()), c"{\n".p());
            {
                let a = print_string(out, entry_indent.p());
                rt::scoped!(string, t = string::with_value(c"name".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(string, t_2 = benchmark.name().str());
                rt::object!(string, t_3 = format_kv(t.p(), t_2));
                print_str(print_string(a, t_3), c"\n".p());
            }
            print_str(print_string(out, indent.p()), c"}".p());
            first = false;
        }
        print_str(print_string(print_str(out, c"\n".p()), inner_indent.p()), c"]\n}\n".p());
    }
}
