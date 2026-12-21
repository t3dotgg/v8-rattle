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
// From third_party/google_benchmark_chrome/src/src/reporter.cc

use crate::imports::{cerr, cout};
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::map::ne;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::string::{add_str_copy, string};
use crate::lib::vector::vector;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BENCHMARK_REPORTER_VTABLE, BenchmarkReporter, BenchmarkReporterContext, BenchmarkReporterRun, RunType,
    get_time_unit_multiplier,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::{
    CPUInfo, CPUInfoScaling, SystemInfo, SystemInfoASLR,
};
use crate::third_party::google_benchmark_chrome::src::src::benchmark::get_global_context;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::log::{get_null_log_instance, shl_i8};
use crate::third_party::google_benchmark_chrome::src::src::string_util::str_format;
use crate::third_party::google_benchmark_chrome::src::src::timers::local_date_time_string;
use rt::{Place as _, Ptr, Text as _};

impl BenchmarkReporter {
    pub unsafe fn construct(&self) {
        self.m().vptr = Ptr::new(rt::table!(BENCHMARK_REPORTER_VTABLE));
        self.m().output_stream = cout.p();
        self.m().error_stream = cerr.p();
    }

    pub unsafe fn destroy(&self) { self.m().vptr = Ptr::new(rt::table!(BENCHMARK_REPORTER_VTABLE)); }

    pub unsafe fn print_basic_context(out: Ptr<ostream>, context: Ptr<BenchmarkReporterContext>) {
        shl_i8::<15>(get_null_log_instance(), Ptr::new(rt::literal(b"cannot be null\0")));
        // Date/time information is not available on QuRT.
        // Attempting to get it via this call cause the binary to crash.
        {
            rt::object!(string, t = local_date_time_string());
            print_str(print_string(out, t), c"\n".p());
        }
        if !(*EXECUTABLE_NAME.p()).is_null() {
            print_str(print_str(print_str(out, c"Running ".p()), *EXECUTABLE_NAME.p()), c"\n".p());
        }
        let info = context.cpu_info;
        print_str(
            print_str(
                print_str(
                    print_str(print_str(out, c"Run on (".p()).shl_i32(info.num_cpus), c" X ".p())
                        .shl_f64(info.cycles_per_second / 1000000.0),
                    c" MHz CPU ".p(),
                ),
                if info.num_cpus > 1 { c"s".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
            ),
            c")\n".p(),
        );
        if !info.caches.empty() {
            print_str(out, c"CPU Caches:\n".p());
            for c_info in rt::each(info.caches.begin().__i, info.caches.end().__i) {
                print_str(
                    print_str(
                        print_string(
                            print_str(print_str(out, c"  L".p()).shl_i32(c_info.level_), c" ".p()),
                            c_info.type_.p(),
                        ),
                        c" ".p(),
                    )
                    .shl_i32(c_info.size / 1024),
                    c" KiB".p(),
                );
                if c_info.num_sharing != 0 {
                    print_str(print_str(out, c" (x".p()).shl_i32(rt::div(info.num_cpus, c_info.num_sharing)), c")".p());
                }
                print_str(out, c"\n".p());
            }
        }
        if !info.load_avg.empty() {
            print_str(out, c"Load Average: ".p());
            let it = info.load_avg.begin();
            while !eq_wrap_iter(it, info.load_avg.end()) {
                {
                    rt::object!(string, t = str_format(c"%.2f".p(), rt::va!(*it.post_inc(0).deref())));
                    print_string(out, t);
                }
                if !eq_wrap_iter(it, info.load_avg.end()) {
                    print_str(out, c", ".p());
                }
            }
            print_str(out, c"\n".p());
        }
        let global_context = *get_global_context();
        if !global_context.is_null() {
            let begin = global_context.begin_mut_3();
            let end = global_context.end_mut_2();
            while ne(begin, end) {
                let kv = begin.deref();
                print_str(
                    print_string(print_str(print_string(out, kv.first.p()), c": ".p()), kv.second.p()),
                    c"\n".p(),
                );
                begin.inc();
            }
        }
        if matches!(info.scaling, CPUInfoScaling::ENABLED) {
            print_str(out, c"***WARNING*** CPU scaling is enabled, the benchmark real time measurements may be noisy and will incur extra overhead.\n".p());
        }
        let sysinfo = context.sys_info;
        if matches!(sysinfo.aslr_status, SystemInfoASLR::ENABLED) {
            print_str(out, c"***WARNING*** ASLR is enabled, the results may have unreproducible noise in them.\n".p());
        }
    }
}

/// No initializer because it's already initialized to NULL.
pub static EXECUTABLE_NAME: rt::Global<Ptr<i8>> = rt::Global::zeroed();

impl BenchmarkReporterContext {
    pub unsafe fn construct(&self) {
        self.m().cpu_info = CPUInfo::get();
        self.m().sys_info = SystemInfo::get();
        self.m().name_field_width = 0;
    }
}

impl BenchmarkReporterRun {
    pub unsafe fn benchmark_name(&self, ret: Ptr<string>) {
        self.run_name.str(ret);
        let _name = rt::guard(ret);
        if matches!(self.run_type, RunType::RT_Aggregate) {
            rt::object!(string, t = add_str_copy(c"_".p(), self.aggregate_name.p()));
            ret.add_assign(t);
        }
        core::mem::forget(_name);
    }

    pub unsafe fn get_adjusted_real_time(&self) -> f64 {
        let mut new_time = self.real_accumulated_time * get_time_unit_multiplier(self.time_unit);
        if self.iterations != 0 {
            new_time /= self.iterations as f64;
        }
        new_time
    }

    pub unsafe fn get_adjusted_cpu_time(&self) -> f64 {
        let mut new_time = self.cpu_accumulated_time * get_time_unit_multiplier(self.time_unit);
        if self.iterations != 0 {
            new_time /= self.iterations as f64;
        }
        new_time
    }
}

impl BenchmarkReporter {
    /// Called instead of running the benchmarks when `--benchmark_list_tests`
    /// is specified, with the benchmarks that were selected to run. The default
    /// implementation prints one benchmark name per line without any markup.
    pub unsafe fn list(&self, benchmarks: Ptr<vector<BenchmarkInstance, allocator<BenchmarkInstance>>>) {
        let out = self.get_output_stream();
        for benchmark in rt::each(benchmarks.begin().__i, benchmarks.end().__i) {
            rt::object!(string, t = benchmark.name().str());
            print_str(print_string(out, t), c"\n".p());
        }
    }
}
