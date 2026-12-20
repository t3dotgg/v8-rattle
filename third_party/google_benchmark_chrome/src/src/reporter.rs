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
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::__utility::pair::pair_const_string_string;
use crate::lib::map::{__map_iterator_5ad6, map_string_string};
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8, string};
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_f64_ptr, op_eq___wrap_iter_const_f64_ptr_ref};
use crate::src::copies::lib::__vector::vector::vector_f64;
use crate::src::copies::lib::map::op_ne___map_iterator_5ad6_ref;
use crate::test_::benchmarks::cpp::copies::lib::__vector::vector::{vector_BenchmarkInstance, vector_CacheInfo};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::{
    BenchmarkName, BenchmarkReporter, BenchmarkReporter_Context, BenchmarkReporter_Run, BenchmarkReporter_VTABLE,
    GetTimeUnitMultiplier,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::{CPUInfo, SystemInfo, system_info_aslr};
use crate::third_party::google_benchmark_chrome::src::src::benchmark::GetGlobalContext;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::log::{
    GetNullLogInstance, internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_84ce5,
};
use crate::third_party::google_benchmark_chrome::src::src::string_util::StrFormat;
use crate::third_party::google_benchmark_chrome::src::src::timers::LocalDateTimeString;

impl BenchmarkReporter {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const BenchmarkReporter_VTABLE.0.0.slots as *const rt::Table;
        (*this).output_stream_ = cout.p();
        (*this).error_stream_ = cerr.p();
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const BenchmarkReporter_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn PrintBasicContext(out: *mut ostream, context: *const BenchmarkReporter_Context) {
        internal_op_shl_i8_array_LogType_ref_i8_array_ref_32_84ce5(
            GetNullLogInstance(),
            c"cannot be null".as_ptr() as *const [i8; 15],
        );
        let Out: *mut ostream = out;
        // Date/time information is not available on QuRT.
        // Attempting to get it via this call cause the binary to crash.
        {
            rt::temp!(t_1, string);
            LocalDateTimeString(t_1.p());
            op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(Out, t_1.live()), c"\n".as_ptr())
        };
        if !(*BenchmarkReporter_Context_executable_name.p()).is_null() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(Out, c"Running ".as_ptr()),
                    *BenchmarkReporter_Context_executable_name.p(),
                ),
                c"\n".as_ptr(),
            );
        }
        let info: *const CPUInfo = (*context).cpu_info;
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_f64(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(Out, c"Run on (".as_ptr()),
                                (*info).num_cpus,
                            ),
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
        if !vector_CacheInfo::empty(&raw const (*info).caches) {
            op_shl_char_traits_i8_i8_ptr(Out, c"CPU Caches:\n".as_ptr());
            for CInfo in rt::each(
                vector_CacheInfo::begin(&raw const (*info).caches).__i_,
                vector_CacheInfo::end_const(&raw const (*info).caches).__i_,
            ) {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_i32(
                                        op_shl_char_traits_i8_i8_ptr(Out, c"  L".as_ptr()),
                                        (*CInfo).level_,
                                    ),
                                    c" ".as_ptr(),
                                ),
                                &raw const (*CInfo).type_,
                            ),
                            c" ".as_ptr(),
                        ),
                        (*CInfo).size / 1024,
                    ),
                    c" KiB".as_ptr(),
                );
                if (*CInfo).num_sharing != 0 {
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(Out, c" (x".as_ptr()),
                            rt::div((*info).num_cpus, (*CInfo).num_sharing),
                        ),
                        c")".as_ptr(),
                    );
                }
                op_shl_char_traits_i8_i8_ptr(Out, c"\n".as_ptr());
            }
        }
        if !vector_f64::empty(&raw const (*info).load_avg) {
            op_shl_char_traits_i8_i8_ptr(Out, c"Load Average: ".as_ptr());
            let mut It = vector_f64::begin_const(&raw const (*info).load_avg);
            while !{
                let a_3 = vector_f64::end_const(&raw const (*info).load_avg);
                op_eq___wrap_iter_const_f64_ptr_ref(It, a_3)
            } {
                {
                    rt::temp!(t_4, string);
                    StrFormat(
                        t_4.p(),
                        c"%.2f".as_ptr(),
                        rt::va!(*__wrap_iter_const_f64_ptr::op_post_inc(&raw mut It, 0).op_deref()),
                    );
                    op_shl_i8_char_traits_i8_allocator_i8(Out, t_4.live())
                };
                let a_6 = vector_f64::end_const(&raw const (*info).load_avg);
                if !op_eq___wrap_iter_const_f64_ptr_ref(It, a_6) {
                    op_shl_char_traits_i8_i8_ptr(Out, c", ".as_ptr());
                }
            }
            op_shl_char_traits_i8_i8_ptr(Out, c"\n".as_ptr());
        }
        let global_context = *GetGlobalContext();
        if !global_context.is_null() {
            let range_2: *mut map_string_string = global_context;
            let mut begin_2 = map_string_string::__Cr_begin_8cb0b(range_2);
            let end_2 = map_string_string::__Cr_end_b1892(range_2);
            while op_ne___map_iterator_5ad6_ref(begin_2, end_2) {
                let kv: *const pair_const_string_string =
                    __map_iterator_5ad6::__Cr_op_deref_const_81bc3(&raw const begin_2);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(Out, &raw const (*kv).first),
                            c": ".as_ptr(),
                        ),
                        &raw const (*kv).second,
                    ),
                    c"\n".as_ptr(),
                );
                __map_iterator_5ad6::__Cr_op_inc_cbe74(&raw mut begin_2);
            }
        }
        if CPUInfo::ENABLED as i32 == (*info).scaling as i32 {
            op_shl_char_traits_i8_i8_ptr(Out, c"***WARNING*** CPU scaling is enabled, the benchmark real time measurements may be noisy and will incur extra overhead.\n".as_ptr());
        }
        let sysinfo: *const SystemInfo = (*context).sys_info;
        if system_info_aslr::ENABLED == (*sysinfo).ASLRStatus {
            op_shl_char_traits_i8_i8_ptr(
                Out,
                c"***WARNING*** ASLR is enabled, the results may have unreproducible noise in them.\n".as_ptr(),
            );
        }
    }
}

// No initializer because it's already initialized to NULL.
pub static BenchmarkReporter_Context_executable_name: rt::Global<*const i8> = rt::Global::zeroed();

impl BenchmarkReporter_Context {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).cpu_info = CPUInfo::Get();
        (*this).sys_info = SystemInfo::Get();
        (*this).name_field_width = 0;
    }
}

impl BenchmarkReporter_Run {
    pub unsafe fn benchmark_name(ret: *mut string, this: *const Self) {
        BenchmarkName::str_(ret, &raw const (*this).run_name);
        let _name = rt::guard(ret);
        if (*this).run_type as i32 == Self::RT_Aggregate as i32 {
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"_".as_ptr(), &raw const (*this).aggregate_name);
                string::op_add_assign_string_ref(ret, t_1.live())
            };
        }
        _name.forget();
    }

    pub unsafe fn GetAdjustedRealTime(this: *const Self) -> f64 {
        let mut new_time: f64 = (*this).real_accumulated_time * GetTimeUnitMultiplier((*this).time_unit);
        if (*this).iterations != 0 {
            new_time /= (*this).iterations as f64;
        }
        new_time
    }

    pub unsafe fn GetAdjustedCPUTime(this: *const Self) -> f64 {
        let mut new_time: f64 = (*this).cpu_accumulated_time * GetTimeUnitMultiplier((*this).time_unit);
        if (*this).iterations != 0 {
            new_time /= (*this).iterations as f64;
        }
        new_time
    }
}

impl BenchmarkReporter {
    pub unsafe fn List(this: *mut Self, benchmarks: *const vector_BenchmarkInstance) {
        let out: *mut ostream = Self::GetOutputStream(this);
        for benchmark in rt::each(
            vector_BenchmarkInstance::begin(benchmarks).__i_,
            vector_BenchmarkInstance::end_const(benchmarks).__i_,
        ) {
            {
                rt::temp!(t_1, string);
                BenchmarkName::str_(t_1.p(), BenchmarkInstance::name(benchmark));
                op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(out, t_1.live()), c"\n".as_ptr())
            };
        }
    }
}
