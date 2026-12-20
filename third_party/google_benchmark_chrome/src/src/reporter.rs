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
use crate::lib::map::{MapStringBasicStringString, __map_iterator, ne};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::string::{add_str, basic_string};
use crate::lib::tree::{TreeIteratorStringBasicStringConst, __tree_node};
use crate::lib::utility::PairStringBasicStringConstStringBasicStringConst;
use crate::lib::vector::{VectorBenchmarkInstance, VectorCacheInfo, VectorF64Allocator};
use crate::opaque::ValueTypeStringBasicStringConst;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BENCHMARK_REPORTER_VTABLE, BenchmarkName, BenchmarkReporter, BenchmarkReporterContext, BenchmarkReporterRun,
    RunType, get_time_unit_multiplier,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::{
    CPUInfo, CPUInfoScaling, SystemInfo, SystemInfoASLR,
};
use crate::third_party::google_benchmark_chrome::src::src::benchmark::get_global_context;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::log::{get_null_log_instance, shl_i8_array};
use crate::third_party::google_benchmark_chrome::src::src::string_util::str_format;
use crate::third_party::google_benchmark_chrome::src::src::timers::local_date_time_string;

impl BenchmarkReporter {
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = &raw const BENCHMARK_REPORTER_VTABLE.0.0.slots as *const rt::Table;
        (*this).output_stream = cout.p();
        (*this).error_stream = cerr.p();
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const BENCHMARK_REPORTER_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn print_basic_context(out: *mut basic_ostream, context: *const BenchmarkReporterContext) {
        shl_i8_array::<15>(get_null_log_instance(), rt::literal(b"cannot be null\0"));
        // Date/time information is not available on QuRT.
        // Attempting to get it via this call cause the binary to crash.
        {
            rt::temp!(t, basic_string<i8>);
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
                    basic_ostream::shl_f64(
                        print_str(
                            basic_ostream::shl_i32(print_str(out, c"Run on (".as_ptr()), (*info).num_cpus),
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
        if !VectorCacheInfo::empty(&raw const (*info).caches) {
            print_str(out, c"CPU Caches:\n".as_ptr());
            for c_info in rt::each(
                VectorCacheInfo::begin_const(&raw const (*info).caches).__i,
                VectorCacheInfo::end_const(&raw const (*info).caches).__i,
            ) {
                print_str(
                    basic_ostream::shl_i32(
                        print_str(
                            print_string(
                                print_str(
                                    basic_ostream::shl_i32(print_str(out, c"  L".as_ptr()), (*c_info).level_),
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
                        basic_ostream::shl_i32(
                            print_str(out, c" (x".as_ptr()),
                            rt::div((*info).num_cpus, (*c_info).num_sharing),
                        ),
                        c")".as_ptr(),
                    );
                }
                print_str(out, c"\n".as_ptr());
            }
        }
        if !VectorF64Allocator::empty(&raw const (*info).load_avg) {
            print_str(out, c"Load Average: ".as_ptr());
            let mut it = VectorF64Allocator::begin_const(&raw const (*info).load_avg);
            while !eq_wrap_iter_wrap_iter::<f64>(it, VectorF64Allocator::end_const(&raw const (*info).load_avg)) {
                {
                    rt::temp!(t, basic_string<i8>);
                    str_format(
                        t.p(),
                        c"%.2f".as_ptr(),
                        rt::va!(*__wrap_iter::<*const f64>::post_inc(&raw mut it, 0).deref()),
                    );
                    print_string(out, t.live());
                }
                if !eq_wrap_iter_wrap_iter::<f64>(it, VectorF64Allocator::end_const(&raw const (*info).load_avg)) {
                    print_str(out, c", ".as_ptr());
                }
            }
            print_str(out, c"\n".as_ptr());
        }
        let global_context = *get_global_context();
        if !global_context.is_null() {
            let mut begin = MapStringBasicStringString::begin_4(global_context);
            let end = MapStringBasicStringString::end_4(global_context);
            while ne::<
                basic_string<i8>,
                basic_string<i8>,
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            >(begin, end)
            {
                let kv = __map_iterator::<TreeIteratorStringBasicStringConst>::deref(&raw const begin)
                    as *const PairStringBasicStringConstStringBasicStringConst;
                print_str(
                    print_string(
                        print_str(print_string(out, &raw const (*kv).first), c": ".as_ptr()),
                        &raw const (*kv).second,
                    ),
                    c"\n".as_ptr(),
                );
                __map_iterator::<TreeIteratorStringBasicStringConst>::inc(&raw mut begin);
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
    pub unsafe fn benchmark_name(ret: *mut basic_string<i8>, this: *const Self) {
        BenchmarkName::str(ret, &raw const (*this).run_name);
        let _name = rt::guard(ret);
        if matches!((*this).run_type, RunType::RT_Aggregate) {
            {
                rt::temp!(t, basic_string<i8>);
                add_str(t.p(), c"_".as_ptr(), &raw const (*this).aggregate_name);
                <basic_string<i8>>::add_assign(ret, t.live());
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
    pub unsafe fn list(this: *mut Self, benchmarks: *const VectorBenchmarkInstance) {
        let out = Self::get_output_stream(this);
        for benchmark in rt::each(
            VectorBenchmarkInstance::begin_const(benchmarks).__i,
            VectorBenchmarkInstance::end_const(benchmarks).__i,
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                BenchmarkName::str(t.p(), BenchmarkInstance::name(benchmark));
                print_str(print_string(out, t.live()), c"\n".as_ptr());
            }
        }
    }
}
