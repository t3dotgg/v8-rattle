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
// From third_party/google_benchmark_chrome/src/src/benchmark_register.cc, third_party/google_benchmark_chrome/src/src/benchmark_register.h

use std::marker::PhantomData;
use crate::lib::algorithm::{for_each, reverse};
use crate::lib::functional::{__policy_storage, function, function_14};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, begin_vector, end_vector};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::ostream::{ostream, print_i8, print_str, print_string};
use crate::lib::string::{eq_str, string};
use crate::lib::type_traits::CallWithI32;
use crate::lib::vector::{VectorBenchmark, VectorIsizePair, VectorIsizeVector, vector};
use crate::test_::benchmarks::cpp::copies::lib::numeric::accumulate_isize;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{
    BENCHMARK_VTABLE, Benchmark, BenchmarkVtable, FunctionBenchmark,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{
    AggregationReportMode, BigO, StatisticUnit, Statistics,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::sysinfo::CPUInfo;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::types::TimeUnit;
use crate::third_party::google_benchmark_chrome::src::src::benchmark::get_default_time_unit;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_api_internal::BenchmarkInstance;
use crate::third_party::google_benchmark_chrome::src::src::log::{get_null_log_instance, shl_i8};
use crate::third_party::google_benchmark_chrome::src::src::mutex::{Mutex, MutexLock};
use crate::third_party::google_benchmark_chrome::src::src::re::Regex;
use crate::third_party::google_benchmark_chrome::src::src::statistics::{
    statistics_cv_plain, statistics_mean_plain, statistics_median_plain, statistics_std_dev_plain,
};
use rt::{Place as _, Ptr, Text as _};

/// Append the powers of 'mult' in the closed interval [lo, hi].
/// Returns iterator to the start of the inserted range.
pub unsafe fn add_powers_i32(
    dst: Ptr<vector<i32, allocator<i32>>>,
    lo: i32,
    hi: i32,
    mult: i32,
) -> __wrap_iter<Ptr<i32>> {
    get_null_log_instance();
    get_null_log_instance();
    get_null_log_instance();
    let start_offset = dst.size();
    // Space out the values in multiples of "mult"
    let mut i: i32 = 1;
    while i <= hi {
        if i >= lo {
            dst.push_back_copy(i);
        }
        // Break the loop here since multiplying by
        // 'mult' would move outside of the range of T
        if i > rt::div(ADD_POWERS_KMAX_I32, mult) {
            break;
        }
        i = i.wrapping_mul(mult);
    }
    dst.begin_mut().add(start_offset as i32 as isize)
}

pub unsafe fn add_powers_isize(
    dst: Ptr<vector<isize, allocator<isize>>>,
    lo: isize,
    hi: isize,
    mult: i32,
) -> __wrap_iter<Ptr<isize>> {
    get_null_log_instance();
    get_null_log_instance();
    get_null_log_instance();
    let start_offset = dst.size();
    // Space out the values in multiples of "mult"
    let mut i: isize = 1;
    while i <= hi {
        if i >= lo {
            dst.push_back_copy(i);
        }
        // Break the loop here since multiplying by
        // 'mult' would move outside of the range of T
        if i > rt::div(ADD_POWERS_KMAX_ISIZE, mult as isize) {
            break;
        }
        i = i.wrapping_mul(mult as isize);
    }
    dst.begin_mut().add(start_offset as i32 as isize)
}

pub const ADD_POWERS_KMAX_I32: i32 = i32::MAX;

pub const ADD_POWERS_KMAX_ISIZE: isize = isize::MAX;

pub unsafe fn add_negated_powers_i32(dst: Ptr<vector<i32, allocator<i32>>>, lo: i32, hi: i32, mult: i32) {
    // We negate lo and hi so we require that they cannot be equal to 'min'.
    get_null_log_instance();
    get_null_log_instance();
    get_null_log_instance();
    get_null_log_instance();
    // Add positive powers, then negate and reverse.
    // Casts necessary since small integers get promoted
    // to 'int' when negating.
    let lo_complement = lo.wrapping_neg();
    let hi_complement = hi.wrapping_neg();
    let it = add_powers_i32(dst, hi_complement, lo_complement, mult);
    for_each(it, dst.end_mut(), AddNegatedPowersClosure::<i32> { _empty: 0, _of: PhantomData });
    reverse(it, dst.end_mut());
}

pub unsafe fn add_negated_powers_isize(dst: Ptr<vector<isize, allocator<isize>>>, lo: isize, hi: isize, mult: i32) {
    // We negate lo and hi so we require that they cannot be equal to 'min'.
    get_null_log_instance();
    get_null_log_instance();
    get_null_log_instance();
    get_null_log_instance();
    // Add positive powers, then negate and reverse.
    // Casts necessary since small integers get promoted
    // to 'int' when negating.
    let lo_complement = lo.wrapping_neg();
    let hi_complement = hi.wrapping_neg();
    let it = add_powers_isize(dst, hi_complement, lo_complement, mult);
    for_each(it, dst.end_mut(), AddNegatedPowersClosure::<isize> { _empty: 0, _of: PhantomData });
    reverse(it, dst.end_mut());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddNegatedPowersClosure<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl AddNegatedPowersClosure<i32> {
    #[inline]
    pub unsafe fn call(&self, t: Ptr<i32>) { *t.m() = (*t).wrapping_mul(-1); }
}

impl AddNegatedPowersClosure<isize> {
    #[inline]
    pub unsafe fn call(&self, t: Ptr<isize>) { *t.m() = (*t).wrapping_mul(-1); }
}

rt::forward!(AddNegatedPowersClosure<i32> as CallWithI32<i32>: call(&self, t: Ptr<i32>) = Self::call);
rt::forward!(AddNegatedPowersClosure<isize> as CallWithI32<isize>: call(&self, t: Ptr<isize>) = Self::call);

pub unsafe fn add_range_i32(dst: Ptr<vector<i32, allocator<i32>>>, lo: i32, hi: i32, mult: i32) {
    get_null_log_instance();
    get_null_log_instance();
    // Add "lo"
    dst.push_back_copy(lo);
    // Handle lo == hi as a special case, so we then know
    // lo < hi and so it is safe to add 1 to lo and subtract 1
    // from hi without falling outside of the range of T.
    if lo == hi {
        return;
    }
    // Ensure that lo_inner <= hi_inner below.
    if lo.wrapping_add(1) == hi {
        dst.push_back_copy(hi);
        return;
    }
    // Add all powers of 'mult' in the range [lo+1, hi-1] (inclusive).
    let lo_inner = lo.wrapping_add(1);
    let hi_inner = hi.wrapping_sub(1);
    // Insert negative values
    if lo_inner < 0 {
        add_negated_powers_i32(dst, lo_inner, hi_inner.min(-1), mult);
    }
    // Treat 0 as a special case (see discussion on #762).
    if lo < 0 && hi >= 0 {
        dst.push_back_move(0);
    }
    // Insert positive values
    if hi_inner > 0 {
        add_powers_i32(dst, lo_inner.max(1), hi_inner, mult);
    }
    // Add "hi" (if different from last value).
    if hi != *dst.back_mut() {
        dst.push_back_copy(hi);
    }
}

pub unsafe fn add_range_isize(dst: Ptr<vector<isize, allocator<isize>>>, lo: isize, hi: isize, mult: i32) {
    get_null_log_instance();
    get_null_log_instance();
    // Add "lo"
    dst.push_back_copy(lo);
    // Handle lo == hi as a special case, so we then know
    // lo < hi and so it is safe to add 1 to lo and subtract 1
    // from hi without falling outside of the range of T.
    if lo == hi {
        return;
    }
    // Ensure that lo_inner <= hi_inner below.
    if lo.wrapping_add(1) == hi {
        dst.push_back_copy(hi);
        return;
    }
    // Add all powers of 'mult' in the range [lo+1, hi-1] (inclusive).
    let lo_inner = lo.wrapping_add(1);
    let hi_inner = hi.wrapping_sub(1);
    // Insert negative values
    if lo_inner < 0 {
        add_negated_powers_isize(dst, lo_inner, hi_inner.min(-1), mult);
    }
    // Treat 0 as a special case (see discussion on #762).
    if lo < 0 && hi >= 0 {
        dst.push_back_move(0);
    }
    // Insert positive values
    if hi_inner > 0 {
        add_powers_isize(dst, lo_inner.max(1), hi_inner, mult);
    }
    // Add "hi" (if different from last value).
    if hi != *dst.back_mut() {
        dst.push_back_copy(hi);
    }
}

/// For non-dense Range, intermediate values are powers of RANGE_MULTIPLIER.
pub const RANGE_MULTIPLIER: i32 = 8;

/// The size of a benchmark family determines is the number of inputs to repeat
/// the benchmark on. If this is "large" then warn the user during configuration.
pub const MAX_FAMILY_SIZE: usize = 100;

pub static DISABLED_PREFIX: rt::Const<[i8; 10]> = rt::Const::new(rt::chars(b"DISABLED_"));

// =============================================================================//
//                         BenchmarkFamilies
// =============================================================================//

/// Class for managing registered benchmarks.  Note that each registered
/// benchmark identifies a family of related benchmarks to run.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BenchmarkFamilies {
    pub families: VectorBenchmark,
    pub mutex: Mutex,
}

impl BenchmarkFamilies {
    #[inline]
    pub unsafe fn destroy(&self) { self.families.destroy_2(); }

    #[inline]
    pub unsafe fn new() -> Self { Self { families: VectorBenchmark::new(), mutex: Mutex::new() } }
}

impl rt::Destroy for BenchmarkFamilies {
    #[inline(always)]
    unsafe fn destroy(this: *mut BenchmarkFamilies) { BenchmarkFamilies::destroy(&*this) }
}

impl BenchmarkFamilies {
    pub unsafe fn get_instance() -> Ptr<Self> {
        if GET_INSTANCE_INSTANCE_GUARD.begin() {
            *GET_INSTANCE_INSTANCE.p().m() = Self::new();
            rt::at_exit!(GET_INSTANCE_INSTANCE.p());
            GET_INSTANCE_INSTANCE_GUARD.end();
        }
        GET_INSTANCE_INSTANCE.p()
    }
}

pub static GET_INSTANCE_INSTANCE: rt::Global<BenchmarkFamilies> = rt::Global::zeroed();

pub static GET_INSTANCE_INSTANCE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl BenchmarkFamilies {
    /// Registers a benchmark family and returns the index assigned to it.
    pub unsafe fn add_benchmark(&self, mut family: unique_ptr<Benchmark, default_delete<Benchmark>>) -> usize {
        let _family = rt::guard(family.p());
        let _l = rt::scoped(MutexLock::new(self.mutex.p()));
        let index = self.families.size();
        self.families.push_back(family.p());
        index
    }

    /// Clear all registered benchmark families.
    pub unsafe fn clear_benchmarks(&self) {
        let _l = rt::scoped(MutexLock::new(self.mutex.p()));
        self.families.clear_2();
        self.families.shrink_to_fit();
    }

    /// Extract the list of benchmark instances that match the specified
    /// regular expression.
    pub unsafe fn find_benchmarks(
        &self,
        spec_: Ptr<string>,
        benchmarks: Ptr<vector<BenchmarkInstance, allocator<BenchmarkInstance>>>,
        err_stream: Ptr<ostream>,
    ) -> bool {
        get_null_log_instance();
        let err = err_stream;
        // Make regular expression out of command-line flag
        rt::scoped!(string, error_msg = string::new());
        rt::object!(re = Regex::construct());
        let mut is_negative_filter = false;
        if *spec_.index_mut(0) as u8 == b'-' {
            spec_.replace_value(0, 1, Ptr::new(rt::EMPTY.as_ptr()));
            is_negative_filter = true;
        }
        if !re.init(spec_, error_msg.p()) {
            print_i8(print_string(print_str(err, c"Could not compile benchmark re: ".p()), error_msg.p()), b'\n' as i8);
            return false;
        }
        // Special list of thread counts to use when none are specified
        rt::scoped!(vector<i32, allocator<i32>>, one_thread = vector::from_initializer_list(initializer_list::<i32>::of(&[1])));
        let mut next_family_index: i32 = 0;
        let _l = rt::scoped(MutexLock::new(self.mutex.p()));
        for family in rt::each(self.families.begin_mut().__i, self.families.end_mut().__i) {
            let family_index = next_family_index;
            let mut per_family_instance_index: i32 = 0;
            // Family was deleted or benchmark doesn't match
            if !family.to_bool() {
                continue;
            }
            if family.args_cnt() == -1 {
                family.args(Ptr::to(&mut rt::scoped(vector::<isize, allocator<isize>>::new()).0));
            }
            let thread_counts: Ptr<vector<i32, allocator<i32>>> =
                if family.thread_counts.empty() { one_thread.p() } else { family.thread_counts.p() };
            let family_size = family.args.size().wrapping_mul(thread_counts.size());
            // The benchmark will be run at least 'family_size' different inputs.
            // If 'family_size' is very large warn the user.
            if family_size > MAX_FAMILY_SIZE {
                print_str(
                    print_str(
                        print_string(print_str(err, c"The number of inputs is very large. ".p()), family.name.p()),
                        c" will be repeated at least ".p(),
                    )
                    .shl_usize(family_size),
                    c" times.\n".p(),
                );
            }
            // reserve in the special case the regex ".", since we know the final
            // family size.  this doesn't take into account any disabled benchmarks
            // so worst case we reserve more than we need.
            if eq_str(spec_, c".".p()) {
                benchmarks.reserve_2(benchmarks.size().wrapping_add(family_size));
            }
            let range = family.args.p();
            for args in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                for num_threads in rt::values(thread_counts.begin().__i, thread_counts.end().__i) {
                    rt::object!(
                        instance = BenchmarkInstance::construct(
                            family.get(),
                            family_index,
                            per_family_instance_index,
                            args,
                            num_threads
                        )
                    );
                    rt::object!(string, full_name = instance.name().str());
                    if full_name.rfind_str(DISABLED_PREFIX.p().cast(), 0) != 0
                        && ((re.match_(full_name) && !is_negative_filter)
                            || (!re.match_(full_name) && is_negative_filter))
                    {
                        benchmarks.push_back_move_2(instance);
                        per_family_instance_index = per_family_instance_index.wrapping_add(1);
                        // Only bump the next family index once we've established that
                        // at least one instance of this family will be run.
                        if next_family_index == family_index {
                            next_family_index = next_family_index.wrapping_add(1);
                        }
                    }
                }
            }
        }
        true
    }
}

pub unsafe fn register_benchmark_internal(
    mut bench: unique_ptr<Benchmark, default_delete<Benchmark>>,
) -> Ptr<Benchmark> {
    let _bench = rt::guard(bench.p());
    let bench_ptr = bench.get();
    let families = BenchmarkFamilies::get_instance();
    families.add_benchmark(unique_ptr::new_move(bench.p()));
    bench_ptr
}

/// FIXME: This function is a hack so that benchmark.cc can access
/// `BenchmarkFamilies`
pub unsafe fn find_benchmarks_internal(
    re: Ptr<string>,
    benchmarks: Ptr<vector<BenchmarkInstance, allocator<BenchmarkInstance>>>,
    err: Ptr<ostream>,
) -> bool {
    BenchmarkFamilies::get_instance().find_benchmarks(Ptr::to(&mut rt::scoped(string::new_copy(re)).0), benchmarks, err)
}

impl Benchmark {
    // =============================================================================//
    //                               Benchmark
    // =============================================================================//

    pub unsafe fn construct(&self, name: Ptr<string>) {
        self.m().vptr = Ptr::new(rt::table!(BENCHMARK_VTABLE));
        self.m().name = string::new_copy(name);
        self.m().aggregation_report_mode = AggregationReportMode::ARM_Unspecified;
        self.m().arg_names = vector::<string, allocator<string>>::new();
        self.m().args = VectorIsizeVector::new();
        self.m().time_unit = get_default_time_unit();
        self.m().use_default_time_unit = true;
        self.m().range_multiplier = RANGE_MULTIPLIER;
        self.m().min_time = 0.0;
        self.m().min_warmup_time = 0.0;
        self.m().iterations = 0;
        self.m().repetitions = 0;
        self.m().measure_process_cpu_time = false;
        self.m().use_real_time = false;
        self.m().use_manual_time = false;
        self.m().complexity = BigO::ONone;
        self.m().complexity_lambda = None;
        self.m().statistics = vector::<Statistics, allocator<Statistics>>::new();
        self.m().thread_counts = vector::<i32, allocator<i32>>::new();
        self.m().setup = function::<*const __policy_storage, *const State>::new();
        self.m().teardown = function::<*const __policy_storage, *const State>::new();
        self.m().threadrunner = function_14::new();
        self.compute_statistics(
            Ptr::to(&mut rt::scoped(string::with_value(c"mean".p(), rt::zeroed!(allocator<i8>))).0),
            Some(statistics_mean_plain),
            StatisticUnit::Time,
        );
        self.compute_statistics(
            Ptr::to(&mut rt::scoped(string::with_value(c"median".p(), rt::zeroed!(allocator<i8>))).0),
            Some(statistics_median_plain),
            StatisticUnit::Time,
        );
        self.compute_statistics(
            Ptr::to(&mut rt::scoped(string::with_value(c"stddev".p(), rt::zeroed!(allocator<i8>))).0),
            Some(statistics_std_dev_plain),
            StatisticUnit::Time,
        );
        self.compute_statistics(
            Ptr::to(&mut rt::scoped(string::with_value(c"cv".p(), rt::zeroed!(allocator<i8>))).0),
            Some(statistics_cv_plain),
            StatisticUnit::Percentage,
        );
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<BenchmarkVtable>>()).delete)(self.p().raw()) }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(BENCHMARK_VTABLE));
        self.threadrunner.destroy();
        self.teardown.destroy();
        self.setup.destroy();
        self.thread_counts.destroy();
        self.statistics.destroy_2();
        self.args.destroy_2();
        self.arg_names.destroy_2();
        self.name.destroy();
    }

    pub unsafe fn name(&self, name: Ptr<string>) -> Ptr<Self> {
        self.set_name(name);
        self.p()
    }

    pub unsafe fn arg(&self, x: isize) -> Ptr<Self> {
        get_null_log_instance();
        self.args.push_back(Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[x]))).0));
        self.p()
    }

    pub unsafe fn unit(&self, unit: TimeUnit) -> Ptr<Self> {
        self.m().time_unit = unit;
        self.m().use_default_time_unit = false;
        self.p()
    }

    pub unsafe fn range(&self, start: isize, limit: isize) -> Ptr<Self> {
        get_null_log_instance();
        rt::scoped!(vector<isize, allocator<isize>>, arglist = vector::<isize, allocator<isize>>::new());
        add_range_isize(arglist.p(), start, limit, self.range_multiplier);
        for i in rt::values(arglist.begin_mut().__i, arglist.end_mut().__i) {
            self.args.push_back(Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[i]))).0));
        }
        self.p()
    }

    pub unsafe fn ranges(&self, ranges: Ptr<VectorIsizePair>) -> Ptr<Self> {
        get_null_log_instance();
        rt::scoped!(VectorIsizeVector, arglists = VectorIsizeVector::with_n(ranges.size()));
        let mut i: usize = 0;
        while i < ranges.size() {
            add_range_isize(
                arglists.index_mut(i),
                ranges.index(i).first,
                ranges.index(i).second,
                self.range_multiplier,
            );
            i += 1;
        }
        self.args_product(arglists.p());
        self.p()
    }

    pub unsafe fn args_product(&self, arglists: Ptr<VectorIsizeVector>) -> Ptr<Self> {
        get_null_log_instance();
        rt::scoped!(vector<usize, allocator<usize>>, indices = vector::<usize, allocator<usize>>::with_n(arglists.size()));
        let total = accumulate_isize(
            begin_vector(arglists),
            end_vector(arglists),
            1,
            |res: usize, arglist: Ptr<vector<isize, allocator<isize>>>| res.wrapping_mul(arglist.size()),
        );
        rt::scoped!(vector<isize, allocator<isize>>, args = vector::<isize, allocator<isize>>::new());
        args.reserve(arglists.size());
        for _ in 0..total {
            let mut arg: usize = 0;
            while arg < arglists.size() {
                args.push_back_copy(*arglists.index(arg).index(*indices.index_mut(arg)));
                arg += 1;
            }
            self.args.push_back_copy_3(args.p());
            args.clear();
            let mut arg: usize = 0;
            loop {
                *indices.index_mut(arg).m() =
                    rt::rem((*indices.index_mut(arg)).wrapping_add(1), arglists.index(arg).size());
                if !(*indices.index_mut({
                    let v = arg;
                    arg = v.wrapping_add(1);
                    v
                }) == 0
                    && arg < arglists.size())
                {
                    break;
                }
            }
        }
        self.p()
    }

    pub unsafe fn arg_name(&self, name: Ptr<string>) -> Ptr<Self> {
        get_null_log_instance();
        self.arg_names.assign_initializer_list_initializer_list_2(initializer_list::<string>::of(
            &rt::scoped([string::new_copy(name)]).0,
        ));
        self.p()
    }

    pub unsafe fn arg_names(&self, names: Ptr<vector<string, allocator<string>>>) -> Ptr<Self> {
        get_null_log_instance();
        self.arg_names.assign_value_vector(names);
        self.p()
    }

    pub unsafe fn dense_range(&self, start: isize, limit: isize, step: i32) -> Ptr<Self> {
        get_null_log_instance();
        get_null_log_instance();
        let mut arg = start;
        while arg <= limit {
            self.args
                .push_back(Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[arg]))).0));
            arg = arg.wrapping_add(step as isize);
        }
        self.p()
    }

    pub unsafe fn args(&self, args: Ptr<vector<isize, allocator<isize>>>) -> Ptr<Self> {
        get_null_log_instance();
        self.args.push_back_copy_3(args);
        self.p()
    }

    pub unsafe fn apply(&self, custom_arguments: Ptr<function<*const __policy_storage, *mut Self>>) -> Ptr<Self> {
        custom_arguments.call(self.p());
        self.p()
    }

    pub unsafe fn setup(&self, setup: Ptr<function<*const __policy_storage, *const State>>) -> Ptr<Self> {
        get_null_log_instance();
        self.setup.assign_move(setup);
        self.p()
    }

    pub unsafe fn setup_copy(&self, setup: Ptr<function<*const __policy_storage, *const State>>) -> Ptr<Self> {
        get_null_log_instance();
        self.setup.assign(setup);
        self.p()
    }

    pub unsafe fn teardown(&self, teardown: Ptr<function<*const __policy_storage, *const State>>) -> Ptr<Self> {
        get_null_log_instance();
        self.teardown.assign_move(teardown);
        self.p()
    }

    pub unsafe fn teardown_copy(&self, teardown: Ptr<function<*const __policy_storage, *const State>>) -> Ptr<Self> {
        get_null_log_instance();
        self.teardown.assign(teardown);
        self.p()
    }

    pub unsafe fn range_multiplier(&self, multiplier: i32) -> Ptr<Self> {
        get_null_log_instance();
        self.m().range_multiplier = multiplier;
        self.p()
    }

    pub unsafe fn min_time(&self, t: f64) -> Ptr<Self> {
        get_null_log_instance();
        get_null_log_instance();
        self.m().min_time = t;
        self.p()
    }

    pub unsafe fn min_warm_up_time(&self, t: f64) -> Ptr<Self> {
        get_null_log_instance();
        get_null_log_instance();
        self.m().min_warmup_time = t;
        self.p()
    }

    pub unsafe fn iterations(&self, n: isize) -> Ptr<Self> {
        get_null_log_instance();
        get_null_log_instance();
        get_null_log_instance();
        self.m().iterations = n;
        self.p()
    }

    pub unsafe fn repetitions(&self, n: i32) -> Ptr<Self> {
        get_null_log_instance();
        self.m().repetitions = n;
        self.p()
    }

    pub unsafe fn report_aggregates_only(&self, value: bool) -> Ptr<Self> {
        self.m().aggregation_report_mode =
            if value { AggregationReportMode::ARM_ReportAggregatesOnly } else { AggregationReportMode::ARM_Default };
        self.p()
    }

    pub unsafe fn display_aggregates_only(&self, value: bool) -> Ptr<Self> {
        // If we were called, the report mode is no longer 'unspecified', in any case.
        self.m().aggregation_report_mode = AggregationReportMode::from_raw(
            self.aggregation_report_mode as u32 | AggregationReportMode::ARM_Default as u32,
        );
        if value {
            self.m().aggregation_report_mode = AggregationReportMode::from_raw(
                self.aggregation_report_mode as u32 | AggregationReportMode::ARM_DisplayReportAggregatesOnly as u32,
            );
        } else {
            self.m().aggregation_report_mode = AggregationReportMode::from_raw(
                self.aggregation_report_mode as u32 & !(AggregationReportMode::ARM_DisplayReportAggregatesOnly as u32),
            );
        }
        self.p()
    }

    pub unsafe fn measure_process_cpu_time(&self) -> Ptr<Self> {
        // Can be used together with use_real_time() / use_manual_time().
        self.m().measure_process_cpu_time = true;
        self.p()
    }

    pub unsafe fn use_real_time(&self) -> Ptr<Self> {
        shl_i8::<57>(
            get_null_log_instance(),
            Ptr::new(rt::literal(b"Cannot set UseRealTime and UseManualTime simultaneously.\0")),
        );
        self.m().use_real_time = true;
        self.p()
    }

    pub unsafe fn use_manual_time(&self) -> Ptr<Self> {
        shl_i8::<57>(
            get_null_log_instance(),
            Ptr::new(rt::literal(b"Cannot set UseRealTime and UseManualTime simultaneously.\0")),
        );
        self.m().use_manual_time = true;
        self.p()
    }

    pub unsafe fn complexity(&self, complexity: BigO) -> Ptr<Self> {
        self.m().complexity = complexity;
        self.p()
    }

    pub unsafe fn complexity_fn(&self, complexity: Option<unsafe fn(isize) -> f64>) -> Ptr<Self> {
        self.m().complexity_lambda = complexity;
        self.m().complexity = BigO::OLambda;
        self.p()
    }

    pub unsafe fn compute_statistics(
        &self,
        name: Ptr<string>,
        mut statistics: Option<unsafe fn(*const vector<f64, allocator<f64>>) -> f64>,
        mut unit: StatisticUnit,
    ) -> Ptr<Self> {
        self.statistics.emplace_back_statistic_unit(name, statistics.p(), unit.p());
        self.p()
    }

    pub unsafe fn threads(&self, t: i32) -> Ptr<Self> {
        get_null_log_instance();
        self.thread_counts.push_back_copy(t);
        self.p()
    }

    pub unsafe fn thread_range(&self, min_threads: i32, max_threads: i32, mult: i32) -> Ptr<Self> {
        get_null_log_instance();
        get_null_log_instance();
        get_null_log_instance();
        add_range_i32(self.thread_counts.p(), min_threads, max_threads, mult);
        self.p()
    }

    pub unsafe fn dense_thread_range(&self, min_threads: i32, max_threads: i32, stride: i32) -> Ptr<Self> {
        get_null_log_instance();
        get_null_log_instance();
        get_null_log_instance();
        let mut i = min_threads;
        while i < max_threads {
            self.thread_counts.push_back_copy(i);
            i = i.wrapping_add(stride);
        }
        self.thread_counts.push_back_copy(max_threads);
        self.p()
    }

    pub unsafe fn thread_per_cpu(&self) -> Ptr<Self> {
        self.thread_counts.push_back_copy(CPUInfo::get().num_cpus);
        self.p()
    }

    pub unsafe fn thread_runner(&self, factory: Ptr<function_14>) -> Ptr<Self> {
        self.threadrunner.assign_move(factory);
        self.p()
    }

    pub unsafe fn set_name(&self, name: Ptr<string>) { self.name.assign_str_str_2(name); }

    pub unsafe fn get_name(&self) -> Ptr<i8> { self.name.c_str() }

    pub unsafe fn args_cnt(&self) -> i32 {
        if self.args.empty() {
            if self.arg_names.empty() {
                return -1;
            }
            return self.arg_names.size() as i32;
        }
        self.args.front().size() as i32
    }

    pub unsafe fn get_arg_name(&self, arg: i32) -> Ptr<i8> {
        get_null_log_instance();
        let uarg = arg as usize;
        get_null_log_instance();
        self.arg_names.index(uarg).c_str()
    }

    pub unsafe fn get_time_unit(&self) -> TimeUnit {
        if self.use_default_time_unit { get_default_time_unit() } else { self.time_unit }
    }
}

impl FunctionBenchmark {
    // =============================================================================//
    //                            FunctionBenchmark
    // =============================================================================//

    pub unsafe fn run(&self, st: Ptr<State>) { rt::known(self.func)(st.raw()); }
}

pub unsafe fn clear_registered_benchmarks() { BenchmarkFamilies::get_instance().clear_benchmarks(); }

pub unsafe fn create_range(ret: Ptr<vector<isize, allocator<isize>>>, lo: isize, hi: isize, multi: i32) {
    *ret.m() = vector::new();
    let _args = rt::guard(ret);
    add_range_isize(ret, lo, hi, multi);
    core::mem::forget(_args);
}

pub unsafe fn create_dense_range(ret: Ptr<vector<isize, allocator<isize>>>, start: isize, limit: isize, step: i32) {
    get_null_log_instance();
    *ret.m() = vector::new();
    let _args = rt::guard(ret);
    let mut arg = start;
    while arg <= limit {
        ret.push_back_copy(arg);
        arg = arg.wrapping_add(step as isize);
    }
    core::mem::forget(_args);
}
