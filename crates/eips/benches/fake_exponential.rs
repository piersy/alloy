use alloy_eips::eip4844::{fake_exponential, fake_exponential_u256, BLOB_GASPRICE_UPDATE_FRACTION};
use alloy_eips::eip7892::{BPO2_BASE_UPDATE_FRACTION};
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn benchmark_fake_exponential(c: &mut Criterion) {
    let mut group = c.benchmark_group("fake_exponential");

    // Small inputs
    group.bench_function("bigint_small", |b| {
        b.iter(|| {
            fake_exponential(
                black_box(1),
                black_box(2),
                black_box(1),
            )
        })
    });

    group.bench_function("u256_small", |b| {
        b.iter(|| {
            fake_exponential_u256(
                black_box(1),
                black_box(2),
                black_box(1),
            )
        })
    });

    // Medium inputs
    group.bench_function("bigint_medium", |b| {
        b.iter(|| {
            fake_exponential(
                black_box(1),
                black_box(50000000),
                black_box(2225652),
            )
        })
    });

    group.bench_function("u256_medium", |b| {
        b.iter(|| {
            fake_exponential_u256(
                black_box(1),
                black_box(50000000),
                black_box(2225652),
            )
        })
    });

    // Large inputs (realistic blob gas calculation)
    group.bench_function("bigint_large", |b| {
        b.iter(|| {
            fake_exponential(
                black_box(1),
                black_box(380928),
                black_box(BLOB_GASPRICE_UPDATE_FRACTION as u128),
            )
        })
    });

    group.bench_function("u256_large", |b| {
        b.iter(|| {
            fake_exponential_u256(
                black_box(1),
                black_box(380928),
                black_box(BLOB_GASPRICE_UPDATE_FRACTION as u128),
            )
        })
    });

    // Realistic
    group.bench_function("bigint_realistic", |b| {
        b.iter(|| {
            fake_exponential(
                black_box(1),
                black_box(193634108),
                black_box(BPO2_BASE_UPDATE_FRACTION),
            )
        })
    });

    group.bench_function("u256_realistic", |b| {
        b.iter(|| {
            fake_exponential_u256(
                black_box(1),
                black_box(193634108),
                black_box(BPO2_BASE_UPDATE_FRACTION),
            )
        })
    });

    // Very large inputs
    group.bench_function("bigint_very_large", |b| {
        b.iter(|| {
            fake_exponential(
                black_box(1),
                black_box(299453931),
                black_box(5007716),
            )
        })
    });

    group.bench_function("u256_very_large", |b| {
        b.iter(|| {
            fake_exponential_u256(
                black_box(1),
                black_box(299453931),
                black_box(5007716),
            )
        })
    });

    // Maximum safe ratio
    group.bench_function("bigint_max_ratio", |b| {
        b.iter(|| {
            fake_exponential(
                black_box(1),
                black_box(88),
                black_box(1),
            )
        })
    });

    group.bench_function("u256_max_ratio", |b| {
        b.iter(|| {
            fake_exponential_u256(
                black_box(1),
                black_box(88),
                black_box(1),
            )
        })
    });

    group.finish();
}

criterion_group!(benches, benchmark_fake_exponential);
criterion_main!(benches);
