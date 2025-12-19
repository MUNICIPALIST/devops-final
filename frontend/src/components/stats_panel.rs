//! Statistics panel components

use leptos::*;

use crate::models::OverallStats;

/// Main statistics dashboard
#[component]
pub fn StatsPanel(stats: OverallStats) -> impl IntoView {
    let retention = stats.retention_rate;
    let streak = stats.streak_days;
    let today_studied = stats.today_studied;
    let today_correct = stats.today_correct;
    let total_cards = stats.total_cards;
    let cards_learned = stats.cards_learned;
    let recent_stats = stats.recent_stats.clone();
    let has_recent = !recent_stats.is_empty();
    
    view! {
        <div class="stats-panel">
            <div class="stats-header">
                <h2>"Your Progress"</h2>
            </div>
            
            <div class="stats-grid">
                <div class="stat-card stat-streak">
                    <div class="stat-icon">"🔥"</div>
                    <div class="stat-value">{streak}</div>
                    <div class="stat-label">"Day Streak"</div>
                </div>
                
                <div class="stat-card stat-today">
                    <div class="stat-icon">"📖"</div>
                    <div class="stat-value">{today_studied}</div>
                    <div class="stat-label">"Studied Today"</div>
                </div>
                
                <div class="stat-card stat-correct">
                    <div class="stat-icon">"✅"</div>
                    <div class="stat-value">{today_correct}</div>
                    <div class="stat-label">"Correct Today"</div>
                </div>
                
                <div class="stat-card stat-retention">
                    <div class="stat-icon">"🎯"</div>
                    <div class="stat-value">{format!("{:.1}%", retention)}</div>
                    <div class="stat-label">"Retention Rate"</div>
                </div>
                
                <div class="stat-card stat-total">
                    <div class="stat-icon">"📚"</div>
                    <div class="stat-value">{total_cards}</div>
                    <div class="stat-label">"Total Cards"</div>
                </div>
                
                <div class="stat-card stat-learned">
                    <div class="stat-icon">"🧠"</div>
                    <div class="stat-value">{cards_learned}</div>
                    <div class="stat-label">"Cards Learned"</div>
                </div>
            </div>
            
            <Show when=move || has_recent>
                <div class="stats-chart">
                    <h3>"Last 7 Days"</h3>
                    <div class="chart-bars">
                        {recent_stats.iter().map(|day| {
                            let studied = day.cards_studied;
                            let max_height = 100;
                            let height = ((studied as f64 / 50.0) * max_height as f64).min(max_height as f64) as i32;
                            view! {
                                <div class="chart-bar-container">
                                    <div
                                        class="chart-bar"
                                        style=format!("height: {}px", height)
                                        title=format!("{} cards", studied)
                                    />
                                    <span class="chart-label">{studied}</span>
                                </div>
                            }
                        }).collect_view()}
                    </div>
                </div>
            </Show>
        </div>
    }
}

/// Mini stats widget for dashboard
#[component]
pub fn MiniStats(
    new_cards: i64,
    due_cards: i64,
    streak: i32,
) -> impl IntoView {
    view! {
        <div class="mini-stats">
            <div class="mini-stat">
                <span class="mini-value">{new_cards}</span>
                <span class="mini-label">"New"</span>
            </div>
            <div class="mini-stat">
                <span class="mini-value">{due_cards}</span>
                <span class="mini-label">"Due"</span>
            </div>
            <div class="mini-stat mini-streak">
                <span class="mini-value">"🔥 "{streak}</span>
                <span class="mini-label">"Streak"</span>
            </div>
        </div>
    }
}

