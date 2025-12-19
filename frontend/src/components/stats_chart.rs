use leptos::*;

use crate::models::DailyStats;

#[component]
pub fn StatsChart(#[prop(into)] stats: Vec<DailyStats>) -> impl IntoView {
    if stats.is_empty() {
        return view! {
            <div class="stats-chart-empty">
                <p>"No review data yet. Start studying to see your progress!"</p>
            </div>
        }
        .into_view();
    }

    // Find max value for scaling
    let max_value = stats
        .iter()
        .map(|s| s.cards_reviewed)
        .max()
        .unwrap_or(1)
        .max(1);

    view! {
        <div class="stats-chart">
            <div class="chart-container">
                {stats
                    .iter()
                    .rev()
                    .take(14)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .map(|stat| {
                        let height = (stat.cards_reviewed as f64 / max_value as f64 * 100.0) as i32;
                        let correct_height = if stat.cards_reviewed > 0 {
                            (stat.correct_count as f64 / stat.cards_reviewed as f64 * height as f64) as i32
                        } else {
                            0
                        };
                        let date = stat.date.split('-').last().unwrap_or(&stat.date);

                        view! {
                            <div class="chart-bar-container">
                                <div class="chart-bar" style=format!("height: {}%", height)>
                                    <div
                                        class="chart-bar-correct"
                                        style=format!("height: {}%", if height > 0 { correct_height * 100 / height } else { 0 })
                                    />
                                </div>
                                <span class="chart-label">{date.to_string()}</span>
                            </div>
                        }
                    })
                    .collect::<Vec<_>>()}
            </div>
            <div class="chart-legend">
                <div class="legend-item">
                    <span class="legend-color legend-correct"></span>
                    <span>"Correct"</span>
                </div>
                <div class="legend-item">
                    <span class="legend-color legend-incorrect"></span>
                    <span>"Incorrect"</span>
                </div>
            </div>
        </div>
    }
    .into_view()
}

#[component]
pub fn StatCard(
    #[prop(into)] title: String,
    #[prop(into)] value: String,
    #[prop(optional)] icon: Option<String>,
    #[prop(optional)] subtitle: Option<String>,
) -> impl IntoView {
    view! {
        <div class="stat-card">
            <Show when=move || icon.is_some()>
                <span class="stat-card-icon">{icon.clone().unwrap_or_default()}</span>
            </Show>
            <div class="stat-card-content">
                <span class="stat-card-value">{value}</span>
                <span class="stat-card-title">{title}</span>
                <Show when=move || subtitle.is_some()>
                    <span class="stat-card-subtitle">{subtitle.clone().unwrap_or_default()}</span>
                </Show>
            </div>
        </div>
    }
}

