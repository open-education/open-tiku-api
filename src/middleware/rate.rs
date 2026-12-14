use actix_web::{
    Error,
    body::MessageBody,
    dev::{ServiceRequest, ServiceResponse},
    error::ErrorTooManyRequests,
    middleware::Next,
};
use governor::{
    Quota, RateLimiter,
    clock::DefaultClock,
    state::{InMemoryState, NotKeyed},
};
use std::{num::NonZeroU32, sync::LazyLock, time::Duration};

// 简单的单机内存限流

type PathLimiter = RateLimiter<NotKeyed, InMemoryState, DefaultClock>;

// 限流单位
// const SEC: Duration = Duration::from_secs(1);
// const MIN: Duration = Duration::from_secs(60);
// const HOUR: Duration = Duration::from_secs(3600);
const DAY: Duration = Duration::from_secs(86400);

static RATE_LIMITERS: LazyLock<Vec<(&'static str, PathLimiter)>> = LazyLock::new(|| {
    // 格式：(路径前缀, 周期内最大次数, 时间周期)
    let whitelist: &[(&str, u32, Duration)] = &[
        ("/file/upload/image", 100, DAY), // 每天 100 次
    ];

    whitelist
        .iter()
        .map(|&(prefix, max_count, period)| {
            let count = NonZeroU32::new(max_count).expect("限流次数必须大于0");
            let replenish_interval = period / count.get();

            let quota = Quota::with_period(replenish_interval)
                .expect("时间周期不能为0")
                .allow_burst(count);

            (prefix, RateLimiter::direct(quota))
        })
        .collect()
});

pub async fn limit(
    req: ServiceRequest,
    next: Next<impl MessageBody>,
) -> Result<ServiceResponse<impl MessageBody>, Error> {
    let path = req.path();

    // 按顺序前缀匹配：命中第一条匹配的规则即执行限流检查
    if let Some((_, limiter)) = RATE_LIMITERS
        .iter()
        .find(|(prefix, _)| path.starts_with(prefix))
    {
        if limiter.check().is_err() {
            return Err(ErrorTooManyRequests("Too Many Requests"));
        }
    }

    next.call(req).await
}
