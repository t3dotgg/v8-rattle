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
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::map::{MapIteratorStringConst, MapStringBasicStringString, ne};
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::string::{add_str_copy, string};
use crate::lib::tree::TreeNodeStringConst;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BENCHMARK_REPORTER_VTABLE, BenchmarkName, BenchmarkReporter, BenchmarkReporterContext, BenchmarkReporterRun,
    RunType, get_time_unit_multiplier,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::{
    CPUInfo, CPUInfoScaling, CacheInfo, SystemInfo, SystemInfoASLR,
};
use crate::third_party::google_benchmark_chrome::src::src::benchmark::get_global_context;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::log::{get_null_log_instance, shl_i8_array};
use crate::third_party::google_benchmark_chrome::src::src::string_util::str_format;
use crate::third_party::google_benchmark_chrome::src::src::timers::local_date_time_string;

impl BenchmarkReporter {
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = rt::table!(BENCHMARK_REPORTER_VTABLE);
        (*this).output_stream = cout.p();
        (*this).error_stream = cerr.p();
    }

    pub unsafe fn destroy(this: *mut Self) { (*this).vptr = rt::table!(BENCHMARK_REPORTER_VTABLE); }

    pub unsafe fn print_basic_context(out: *mut ostream, context: *const BenchmarkReporterContext) {
        shl_i8_array::<15>(get_null_log_instance(), rt::literal(b"cannot be null\0"));
        // Date/time information is not available on QuRT.
        // Attempting to get it via this call cause the binary to crash.
        {
            rt::temp!(t, string);
            local_date_time_string(t.p());
            print_str(print_string(out, t.live()), c"\n".as_ptr());
        }
        if !(*EXECUTABLE_NAME.p()).is_null() {
            print_str(print_str(print_str(out, c"Running ".as_ptr()), *EXECUTABLE_NAME.p()), c"\n".as_ptr());
        }
        let info = (*context).cpu_info;
        print_str(
            print_str(
                print_str(
                    ostream::shl_f64(
                        print_str(
                            ostream::shl_i32(print_str(out, c"Run on (".as_ptr()), (*info).num_cpus),
                            c" X ".as_ptr(),
                        ),
                        (*info).cycles_per_second / 1000000.0,
                    ),
                    c" MHz CPU ".as_ptr(),
                ),
                if (*info).num_cpus > 1 { c"s".as_ptr() } else { rt::EMPTY.as_ptr() },
            ),
            c")\n".as_ptr(),
        );
        if !vector::<CacheInfo, allocator<CacheInfo>>::empty(&raw const (*info).caches) {
            print_str(out, c"CPU Caches:\n".as_ptr());
            for c_info in rt::each(
                vector::<CacheInfo, allocator<CacheInfo>>::begin(&raw const (*info).caches).__i,
                vector::<CacheInfo, allocator<CacheInfo>>::end(&raw const (*info).caches).__i,
            ) {
                print_str(
                    ostream::shl_i32(
                        print_str(
                            print_string(
                                print_str(
                                    ostream::shl_i32(print_str(out, c"  L".as_ptr()), (*c_info).level_),
                                    c" ".as_ptr(),
                                ),
                                &raw const (*c_info).type_,
                            ),
                            c" ".as_ptr(),
                        ),
                        (*c_info).size / 1024,
                    ),
                    c" KiB".as_ptr(),
                );
                if (*c_info).num_sharing != 0 {
                    print_str(
                        ostream::shl_i32(
                            print_str(out, c" (x".as_ptr()),
                            rt::div((*info).num_cpus, (*c_info).num_sharing),
                        ),
                        c")".as_ptr(),
                    );
                }
                print_str(out, c"\n".as_ptr());
            }
        }
        if !vector::<f64, allocator<f64>>::empty(&raw const (*info).load_avg) {
            print_str(out, c"Load Average: ".as_ptr());
            let mut it = vector::<f64, allocator<f64>>::begin(&raw const (*info).load_avg);
            while !eq_wrap_iter_wrap_iter::<f64>(it, vector::<f64, allocator<f64>>::end(&raw const (*info).load_avg)) {
                {
                    rt::temp!(t, string);
                    str_format(
                        t.p(),
                        c"%.2f".as_ptr(),
                        rt::va!(*__wrap_iter::<*const f64>::post_inc(&raw mut it, 0).deref()),
                    );
                    print_string(out, t.live());
                }
                if !eq_wrap_iter_wrap_iter::<f64>(it, vector::<f64, allocator<f64>>::end(&raw const (*info).load_avg)) {
                    print_str(out, c", ".as_ptr());
                }
            }
            print_str(out, c"\n".as_ptr());
        }
        let global_context = *get_global_context();
        if !global_context.is_null() {
            let mut begin = MapStringBasicStringString::begin_mut_3(global_context);
            let end = MapStringBasicStringString::end_mut_2(global_context);
            while ne::<string, string, TreeNodeStringConst>(begin, end) {
                let kv = MapIteratorStringConst::deref(&raw const begin) as *const pair<string, string>;
                print_str(
                    print_string(
                        print_str(print_string(out, &raw const (*kv).first), c": ".as_ptr()),
                        &raw const (*kv).second,
                    ),
                    c"\n".as_ptr(),
                );
                MapIteratorStringConst::inc(&raw mut begin);
            }
        }
        if matches!((*info).scaling, CPUInfoScaling::ENABLED) {
            print_str(out, c"***WARNING*** CPU scaling is enabled, the benchmark real time measurements may be noisy and will incur extra overhead.\n".as_ptr());
        }
        let sysinfo = (*context).sys_info;
        if matches!((*sysinfo).aslr_status, SystemInfoASLR::ENABLED) {
            print_str(
                out,
                c"***WARNING*** ASLR is enabled, the results may have unreproducible noise in them.\n".as_ptr(),
            );
        }
    }
}

/// No initializer because it's already initialized to NULL.
pub static EXECUTABLE_NAME: rt::Global<*const i8> = rt::Global::zeroed();

impl BenchmarkReporterContext {
    pub unsafe fn construct(this: *mut Self) {
        (*this).cpu_info = CPUInfo::get();
        (*this).sys_info = SystemInfo::get();
        (*this).name_field_width = 0;
    }
}

impl BenchmarkReporterRun {
    pub unsafe fn benchmark_name(ret: *mut string, this: *const Self) {
        BenchmarkName::str(ret, &raw const (*this).run_name);
        let _name = rt::guard(ret);
        if matches!((*this).run_type, RunType::RT_Aggregate) {
            {
                rt::temp!(t, string);
                add_str_copy(t.p(), c"_".as_ptr(), &raw const (*this).aggregate_name);
                string::add_assign(ret, t.live());
            }
        }
        core::mem::forget(_name);
    }

    pub unsafe fn get_adjusted_real_time(this: *const Self) -> f64 {
        let mut new_time = (*this).real_accumulated_time * get_time_unit_multiplier((*this).time_unit);
        if (*this).iterations != 0 {
            new_time /= (*this).iterations as f64;
        }
        new_time
    }

    pub unsafe fn get_adjusted_cpu_time(this: *const Self) -> f64 {
        let mut new_time = (*this).cpu_accumulated_time * get_time_unit_multiplier((*this).time_unit);
        if (*this).iterations != 0 {
            new_time /= (*this).iterations as f64;
        }
        new_time
    }
}

impl BenchmarkReporter {
    /// Called instead of running the benchmarks when `--benchmark_list_tests`
    /// is specified, with the benchmarks that were selected to run. The default
    /// implementation prints one benchmark name per line without any markup.
    pub unsafe fn list(this: *mut Self, benchmarks: *const vector<BenchmarkInstance, allocator<BenchmarkInstance>>) {
        let out = Self::get_output_stream(this);
        for benchmark in rt::each(
            vector::<BenchmarkInstance, allocator<BenchmarkInstance>>::begin(benchmarks).__i,
            vector::<BenchmarkInstance, allocator<BenchmarkInstance>>::end(benchmarks).__i,
        ) {
            {
                rt::temp!(t, string);
                BenchmarkName::str(t.p(), BenchmarkInstance::name(benchmark));
                print_str(print_string(out, t.live()), c"\n".as_ptr());
            }
        }
    }
}
