use std::sync::Arc;

use chrono::Utc;
use uuid::Uuid;

use crate::{
    app_state::AppState,
    models::software::{
        CreatePackageRequest, CreateReviewRequest, CreateVersionRequest, DownloadRequest,
        Package, PackageQuery, PackageReview, PackageVersion, UpdatePackageRequest,
        UpdateReviewRequest,
    },
};

pub struct SoftwareService;

impl SoftwareService {
    // ── Packages ─────────────────────────────────────────────────────────────

    pub async fn list_packages(state: &Arc<AppState>, query: PackageQuery) -> Vec<Package> {
        let packages = state.software_packages.read().await;
        packages
            .iter()
            .filter(|p| {
                if let Some(ref featured) = query.featured {
                    if p.is_featured != *featured {
                        return false;
                    }
                }
                if let Some(ref category) = query.category {
                    if !p.category.eq_ignore_ascii_case(category) {
                        return false;
                    }
                }
                if let Some(ref tag) = query.tag {
                    if !p.tags.iter().any(|t| t.eq_ignore_ascii_case(tag)) {
                        return false;
                    }
                }
                if let Some(ref search) = query.search {
                    let s = search.to_lowercase();
                    if !p.name.to_lowercase().contains(&s)
                        && !p.description.to_lowercase().contains(&s)
                    {
                        return false;
                    }
                }
                true
            })
            .cloned()
            .collect()
    }

    pub async fn get_package_by_slug(state: &Arc<AppState>, slug: &str) -> Option<Package> {
        let packages = state.software_packages.read().await;
        packages.iter().find(|p| p.slug == slug).cloned()
    }

    pub async fn get_package_by_id(state: &Arc<AppState>, id: &str) -> Option<Package> {
        let packages = state.software_packages.read().await;
        packages.iter().find(|p| p.id == id).cloned()
    }

    pub async fn create_package(
        state: &Arc<AppState>,
        req: CreatePackageRequest,
    ) -> Result<Package, String> {
        // slug uniqueness check
        {
            let packages = state.software_packages.read().await;
            if packages.iter().any(|p| p.slug == req.slug) {
                return Err("Slug already taken".to_string());
            }
        }
        let now = Utc::now();
        let pkg = Package {
            id: Uuid::new_v4().to_string(),
            name: req.name,
            slug: req.slug,
            description: req.description,
            long_description: req.long_description,
            category: req.category,
            tags: req.tags,
            icon: req.icon,
            repository_url: req.repository_url,
            website_url: req.website_url,
            author_id: req.author_id,
            author_name: req.author_name,
            is_featured: false,
            total_downloads: 0,
            latest_version: None,
            avg_rating: 0.0,
            review_count: 0,
            created_at: now,
            updated_at: now,
        };
        state.software_packages.write().await.push(pkg.clone());
        Ok(pkg)
    }

    pub async fn update_package(
        state: &Arc<AppState>,
        id: &str,
        req: UpdatePackageRequest,
    ) -> Option<Package> {
        let mut packages = state.software_packages.write().await;
        let pkg = packages.iter_mut().find(|p| p.id == id)?;
        if let Some(v) = req.name { pkg.name = v; }
        if let Some(v) = req.description { pkg.description = v; }
        if let Some(v) = req.long_description { pkg.long_description = v; }
        if let Some(v) = req.category { pkg.category = v; }
        if let Some(v) = req.tags { pkg.tags = v; }
        if let Some(v) = req.icon { pkg.icon = v; }
        pkg.repository_url = req.repository_url.or(pkg.repository_url.clone());
        pkg.website_url = req.website_url.or(pkg.website_url.clone());
        pkg.updated_at = Utc::now();
        Some(pkg.clone())
    }

    pub async fn delete_package(state: &Arc<AppState>, id: &str) -> bool {
        let mut packages = state.software_packages.write().await;
        let before = packages.len();
        packages.retain(|p| p.id != id);
        packages.len() < before
    }

    pub async fn set_featured(state: &Arc<AppState>, id: &str, featured: bool) -> Option<Package> {
        let mut packages = state.software_packages.write().await;
        let pkg = packages.iter_mut().find(|p| p.id == id)?;
        pkg.is_featured = featured;
        pkg.updated_at = Utc::now();
        Some(pkg.clone())
    }

    // ── Versions ─────────────────────────────────────────────────────────────

    pub async fn list_versions(state: &Arc<AppState>, package_id: &str) -> Vec<PackageVersion> {
        let versions = state.software_versions.read().await;
        versions
            .iter()
            .filter(|v| v.package_id == package_id)
            .cloned()
            .collect()
    }

    pub async fn get_version(
        state: &Arc<AppState>,
        package_id: &str,
        version_str: &str,
    ) -> Option<PackageVersion> {
        let versions = state.software_versions.read().await;
        versions
            .iter()
            .find(|v| v.package_id == package_id && v.version == version_str)
            .cloned()
    }

    pub async fn create_version(
        state: &Arc<AppState>,
        package_id: &str,
        req: CreateVersionRequest,
    ) -> Result<PackageVersion, String> {
        // Check package exists
        {
            let packages = state.software_packages.read().await;
            if !packages.iter().any(|p| p.id == package_id) {
                return Err("Package not found".to_string());
            }
        }
        // Duplicate version check
        {
            let versions = state.software_versions.read().await;
            if versions
                .iter()
                .any(|v| v.package_id == package_id && v.version == req.version)
            {
                return Err("Version already exists for this package".to_string());
            }
        }
        let version = PackageVersion {
            id: Uuid::new_v4().to_string(),
            package_id: package_id.to_string(),
            version: req.version.clone(),
            changelog: req.changelog,
            platforms: req.platforms,
            is_stable: req.is_stable,
            download_count: 0,
            created_at: Utc::now(),
        };
        state.software_versions.write().await.push(version.clone());

        // Update package latest_version if this is stable
        if req.is_stable {
            let mut packages = state.software_packages.write().await;
            if let Some(pkg) = packages.iter_mut().find(|p| p.id == package_id) {
                pkg.latest_version = Some(req.version);
                pkg.updated_at = Utc::now();
            }
        }
        Ok(version)
    }

    /// Increment the download counter for a specific platform within a version.
    /// Also bumps the package's total_downloads.
    pub async fn record_download(
        state: &Arc<AppState>,
        package_id: &str,
        version_str: &str,
        req: DownloadRequest,
    ) -> Option<PackageVersion> {
        {
            let mut versions = state.software_versions.write().await;
            let version = versions
                .iter_mut()
                .find(|v| v.package_id == package_id && v.version == version_str)?;
            version.download_count += 1;
            if let Some(pr) = version.platforms.iter_mut().find(|p| p.platform == req.platform) {
                pr.download_count += 1;
            }
            // We need a clone before releasing the write lock
            let v = version.clone();
            drop(versions);

            // Bump package total
            let mut packages = state.software_packages.write().await;
            if let Some(pkg) = packages.iter_mut().find(|p| p.id == package_id) {
                pkg.total_downloads += 1;
            }
            return Some(v);
        }
    }

    // ── Reviews ───────────────────────────────────────────────────────────────

    pub async fn list_reviews(state: &Arc<AppState>, package_id: &str) -> Vec<PackageReview> {
        let reviews = state.software_reviews.read().await;
        reviews
            .iter()
            .filter(|r| r.package_id == package_id)
            .cloned()
            .collect()
    }

    pub async fn create_review(
        state: &Arc<AppState>,
        package_id: &str,
        req: CreateReviewRequest,
    ) -> Result<PackageReview, String> {
        if req.rating < 1 || req.rating > 5 {
            return Err("Rating must be between 1 and 5".to_string());
        }
        // Check package exists
        {
            let packages = state.software_packages.read().await;
            if !packages.iter().any(|p| p.id == package_id) {
                return Err("Package not found".to_string());
            }
        }
        let now = Utc::now();
        let review = PackageReview {
            id: Uuid::new_v4().to_string(),
            package_id: package_id.to_string(),
            author_id: req.author_id,
            author_name: req.author_name,
            rating: req.rating,
            title: req.title,
            body: req.body,
            created_at: now,
            updated_at: now,
        };
        state.software_reviews.write().await.push(review.clone());
        Self::recalculate_rating(state, package_id).await;
        Ok(review)
    }

    pub async fn update_review(
        state: &Arc<AppState>,
        review_id: &str,
        req: UpdateReviewRequest,
    ) -> Option<PackageReview> {
        let package_id = {
            let mut reviews = state.software_reviews.write().await;
            let r = reviews.iter_mut().find(|r| r.id == review_id)?;
            if let Some(v) = req.rating {
                if v >= 1 && v <= 5 { r.rating = v; }
            }
            if let Some(v) = req.title { r.title = v; }
            if let Some(v) = req.body { r.body = v; }
            r.updated_at = Utc::now();
            r.package_id.clone()
        };
        Self::recalculate_rating(state, &package_id).await;
        let reviews = state.software_reviews.read().await;
        reviews.iter().find(|r| r.id == review_id).cloned()
    }

    pub async fn delete_review(state: &Arc<AppState>, review_id: &str) -> bool {
        let package_id = {
            let reviews = state.software_reviews.read().await;
            reviews.iter().find(|r| r.id == review_id).map(|r| r.package_id.clone())
        };
        let mut reviews = state.software_reviews.write().await;
        let before = reviews.len();
        reviews.retain(|r| r.id != review_id);
        let removed = reviews.len() < before;
        drop(reviews);
        if removed {
            if let Some(pid) = package_id {
                Self::recalculate_rating(state, &pid).await;
            }
        }
        removed
    }

    // ── Categories ────────────────────────────────────────────────────────────

    pub async fn list_categories(state: &Arc<AppState>) -> Vec<String> {
        state.software_categories.read().await.clone()
    }

    // ── Helpers ───────────────────────────────────────────────────────────────

    async fn recalculate_rating(state: &Arc<AppState>, package_id: &str) {
        let (sum, count) = {
            let reviews = state.software_reviews.read().await;
            let pkg_reviews: Vec<_> = reviews.iter().filter(|r| r.package_id == package_id).collect();
            let count = pkg_reviews.len() as u32;
            let sum: u32 = pkg_reviews.iter().map(|r| r.rating as u32).sum();
            (sum, count)
        };
        let mut packages = state.software_packages.write().await;
        if let Some(pkg) = packages.iter_mut().find(|p| p.id == package_id) {
            pkg.review_count = count;
            pkg.avg_rating = if count > 0 { sum as f32 / count as f32 } else { 0.0 };
        }
    }
}
