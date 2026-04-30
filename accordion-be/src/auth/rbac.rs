// BSM-CODE: accordion.auth.rbac()
// Role-based access control matrix.
// Generated from schema entity definitions.
// Every route is protected by default — public routes are explicit exceptions.

use std::collections::HashMap;
use crate::schema::types::EntityDef;

/// Permission actions available per entity.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Permission {
    Create,
    Read,
    Update,
    Delete,
    Audit,
}

impl Permission {
    fn from_str(s: &str) -> Option<Self> {
        match s {
            "create" => Some(Permission::Create),
            "read" => Some(Permission::Read),
            "update" => Some(Permission::Update),
            "delete" => Some(Permission::Delete),
            "audit" => Some(Permission::Audit),
            _ => None,
        }
    }
}

/// RBAC matrix: role → entity → Set<Permission>
#[derive(Debug, Clone, Default)]
pub struct RBACMatrix {
    /// rules[role][entity] = set of allowed permissions
    rules: HashMap<String, HashMap<String, Vec<Permission>>>,
}

impl RBACMatrix {
    /// Build RBAC matrix from schema entity definitions.
    /// Default grants:
    ///   admin  → all permissions on every entity
    ///   user   → Read + Create
    ///   guest  → Read only
    /// Entity-level `permissions` blocks override the defaults.
    pub fn from_entities(entities: &[EntityDef]) -> Self {
        let mut matrix = Self::default();

        for entity in entities {
            // Default role grants
            matrix.grant("admin", &entity.name, all_permissions());
            matrix.grant("user", &entity.name, vec![Permission::Read, Permission::Create]);
            matrix.grant("guest", &entity.name, vec![Permission::Read]);

            // Schema-defined overrides
            for (role, perms) in &entity.permissions {
                let permissions: Vec<Permission> =
                    perms.iter().filter_map(|p| Permission::from_str(p)).collect();
                if !permissions.is_empty() {
                    matrix.grant(role, &entity.name, permissions);
                }
            }
        }

        matrix
    }

    /// Grant a set of permissions to a role on an entity.
    pub fn grant(&mut self, role: &str, entity: &str, permissions: Vec<Permission>) {
        self.rules
            .entry(role.to_string())
            .or_default()
            .insert(entity.to_string(), permissions);
    }

    /// Check if a role has a specific permission on an entity.
    /// Returns false for any unknown role/entity combination.
    pub fn check(&self, role: &str, entity: &str, permission: &Permission) -> bool {
        self.rules
            .get(role)
            .and_then(|entities| entities.get(entity))
            .map(|perms| perms.contains(permission))
            .unwrap_or(false)
    }

    /// Check read permission (shorthand used by list/read handlers).
    pub fn can_read(&self, role: &str, entity: &str) -> bool {
        self.check(role, entity, &Permission::Read)
    }

    /// Check write permission (used by create/update handlers).
    pub fn can_write(&self, role: &str, entity: &str) -> bool {
        self.check(role, entity, &Permission::Create)
            || self.check(role, entity, &Permission::Update)
    }

    /// Check delete permission.
    pub fn can_delete(&self, role: &str, entity: &str) -> bool {
        self.check(role, entity, &Permission::Delete)
    }

    /// Check audit access.
    pub fn can_audit(&self, role: &str, entity: &str) -> bool {
        self.check(role, entity, &Permission::Audit)
    }
}

fn all_permissions() -> Vec<Permission> {
    vec![
        Permission::Create,
        Permission::Read,
        Permission::Update,
        Permission::Delete,
        Permission::Audit,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_entity(name: &str) -> EntityDef {
        EntityDef {
            name: name.to_string(),
            fields: vec![],
            relations: vec![],
            audit: false,
            soft_delete: true,
            offline_capable: false,
            permissions: Default::default(),
        }
    }

    #[test]
    fn test_default_grants() {
        let entities = vec![make_entity("task")];
        let rbac = RBACMatrix::from_entities(&entities);

        assert!(rbac.check("admin", "task", &Permission::Delete));
        assert!(rbac.check("user", "task", &Permission::Read));
        assert!(!rbac.check("user", "task", &Permission::Delete));
        assert!(!rbac.check("guest", "task", &Permission::Create));
    }

    #[test]
    fn test_unknown_role_denied() {
        let entities = vec![make_entity("task")];
        let rbac = RBACMatrix::from_entities(&entities);
        assert!(!rbac.check("hacker", "task", &Permission::Read));
    }
}
