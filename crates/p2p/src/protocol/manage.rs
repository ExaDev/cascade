//! The XDR codec for the management plane: scopes, commands, grants and results.

use anyhow::Result;

use super::{
    BepMessage, MAX_EXEC_LIST_LEN, ManageCommand, ManageConfigFormat, ManageErrorKind, ManageGrant,
    ManageResult, ManageScope, decode_i32, decode_i64, decode_opaque, decode_opt_i64,
    decode_opt_string, decode_string, decode_string_list, decode_u16, decode_u32, decode_u64,
    encode_i32, encode_i64, encode_opaque, encode_opt_i64, encode_opt_string, encode_string,
    encode_string_list, encode_u32, encode_u64,
};

/// Wire discriminant for a [`ManageResult::Ok`] outcome inside a
/// [`BepMessage::ManageResponse`] frame.
pub(super) const MANAGE_RESULT_OK: u32 = 0;

/// Wire discriminant for a [`ManageResult::Err`] outcome inside a
/// [`BepMessage::ManageResponse`] frame.
pub(super) const MANAGE_RESULT_ERR: u32 = 1;

/// Wire discriminant for a [`ManageResult::ExecSpawned`] outcome inside a
/// [`BepMessage::ManageResponse`] frame. Carries the new exec session id a
/// `pty.spawn` / `proc.spawn` command minted. FROZEN at 2.
pub(super) const MANAGE_RESULT_EXEC_SPAWNED: u32 = 2;

/// Wire discriminant for a node-wide [`ManageScope`].
pub(super) const MANAGE_SCOPE_NODE: u32 = 0;

/// Wire discriminant for a folder-scoped [`ManageScope`].
pub(super) const MANAGE_SCOPE_FOLDER: u32 = 1;

/// Wire discriminant for [`ManageConfigFormat::Gitignore`].
pub(super) const MANAGE_CONFIG_FORMAT_GITIGNORE: u32 = 0;

/// Wire discriminant for [`ManageConfigFormat::Toml`].
pub(super) const MANAGE_CONFIG_FORMAT_TOML: u32 = 1;

/// Wire discriminant for [`ManageConfigFormat::Yaml`].
pub(super) const MANAGE_CONFIG_FORMAT_YAML: u32 = 2;

/// Wire discriminant for [`ManageConfigFormat::Json`].
pub(super) const MANAGE_CONFIG_FORMAT_JSON: u32 = 3;

/// Wire discriminant for [`ManageCommand::StatusRead`].
pub(super) const MANAGE_CMD_STATUS_READ: u32 = 0;

/// Wire discriminant for [`ManageCommand::Pin`].
pub(super) const MANAGE_CMD_PIN: u32 = 1;

/// Wire discriminant for [`ManageCommand::Unpin`].
pub(super) const MANAGE_CMD_UNPIN: u32 = 2;

/// Wire discriminant for [`ManageCommand::CacheEvict`].
pub(super) const MANAGE_CMD_CACHE_EVICT: u32 = 3;

/// Wire discriminant for [`ManageCommand::CacheWarm`].
pub(super) const MANAGE_CMD_CACHE_WARM: u32 = 4;

/// Wire discriminant for [`ManageCommand::ConfigPush`].
pub(super) const MANAGE_CMD_CONFIG_PUSH: u32 = 5;

/// Wire discriminant for [`ManageCommand::PolicySet`].
pub(super) const MANAGE_CMD_POLICY_SET: u32 = 6;

/// Wire discriminant for [`ManageCommand::BackendAdd`].
pub(super) const MANAGE_CMD_BACKEND_ADD: u32 = 7;

/// Wire discriminant for [`ManageCommand::BackendRemove`].
pub(super) const MANAGE_CMD_BACKEND_REMOVE: u32 = 8;

/// Wire discriminant for [`ManageCommand::Restart`].
pub(super) const MANAGE_CMD_RESTART: u32 = 9;

/// Wire discriminant for [`ManageCommand::Stop`].
pub(super) const MANAGE_CMD_STOP: u32 = 10;

/// Wire discriminant for [`ManageCommand::GrantAdd`].
pub(super) const MANAGE_CMD_GRANT_ADD: u32 = 11;

/// Wire discriminant for [`ManageCommand::GrantRevoke`].
pub(super) const MANAGE_CMD_GRANT_REVOKE: u32 = 12;

/// Wire discriminant for [`ManageCommand::PtySpawn`]. FROZEN.
pub(super) const MANAGE_CMD_PTY_SPAWN: u32 = 13;

/// Wire discriminant for [`ManageCommand::PtyWrite`]. FROZEN.
pub(super) const MANAGE_CMD_PTY_WRITE: u32 = 14;

/// Wire discriminant for [`ManageCommand::PtyResize`]. FROZEN.
pub(super) const MANAGE_CMD_PTY_RESIZE: u32 = 15;

/// Wire discriminant for [`ManageCommand::PtyKill`]. FROZEN.
pub(super) const MANAGE_CMD_PTY_KILL: u32 = 16;

/// Wire discriminant for [`ManageCommand::ProcSpawn`]. FROZEN.
pub(super) const MANAGE_CMD_PROC_SPAWN: u32 = 17;

/// Wire discriminant for [`ManageCommand::ProcSignal`]. FROZEN.
pub(super) const MANAGE_CMD_PROC_SIGNAL: u32 = 18;

/// Wire discriminant for [`ManageCommand::ProcKill`]. FROZEN.
pub(super) const MANAGE_CMD_PROC_KILL: u32 = 19;

/// Wire discriminant for [`ManageErrorKind::Unauthorised`].
pub(super) const MANAGE_ERR_UNAUTHORISED: u32 = 0;

/// Wire discriminant for [`ManageErrorKind::Failed`].
pub(super) const MANAGE_ERR_FAILED: u32 = 1;

pub(super) fn encode_manage_scope(buf: &mut Vec<u8>, scope: &ManageScope) -> Result<()> {
    match scope {
        ManageScope::Node => encode_u32(buf, MANAGE_SCOPE_NODE),
        ManageScope::Folder { path } => {
            encode_u32(buf, MANAGE_SCOPE_FOLDER);
            encode_string(buf, path)?;
        }
    }
    Ok(())
}

pub(super) fn encode_manage_command(buf: &mut Vec<u8>, command: &ManageCommand) -> Result<()> {
    match command {
        ManageCommand::StatusRead => encode_u32(buf, MANAGE_CMD_STATUS_READ),
        ManageCommand::Pin {
            path_glob,
            recursive,
        } => {
            encode_u32(buf, MANAGE_CMD_PIN);
            encode_string(buf, path_glob)?;
            encode_u32(buf, u32::from(*recursive));
        }
        ManageCommand::Unpin { path_glob } => {
            encode_u32(buf, MANAGE_CMD_UNPIN);
            encode_string(buf, path_glob)?;
        }
        ManageCommand::CacheEvict => encode_u32(buf, MANAGE_CMD_CACHE_EVICT),
        ManageCommand::CacheWarm { path_glob } => {
            encode_u32(buf, MANAGE_CMD_CACHE_WARM);
            encode_string(buf, path_glob)?;
        }
        ManageCommand::ConfigPush {
            format,
            folder,
            body,
        } => {
            encode_u32(buf, MANAGE_CMD_CONFIG_PUSH);
            encode_u32(buf, manage_config_format_tag(*format));
            encode_string(buf, folder)?;
            encode_string(buf, body)?;
        }
        ManageCommand::PolicySet {
            path_glob,
            max_age_secs,
            max_file_size,
            priority,
        } => {
            encode_u32(buf, MANAGE_CMD_POLICY_SET);
            encode_string(buf, path_glob)?;
            encode_opt_i64(buf, *max_age_secs);
            encode_opt_i64(buf, *max_file_size);
            encode_i32(buf, *priority);
        }
        ManageCommand::BackendAdd {
            name,
            backend_type,
            mount_path,
            config_toml,
        } => {
            encode_u32(buf, MANAGE_CMD_BACKEND_ADD);
            encode_string(buf, name)?;
            encode_string(buf, backend_type)?;
            encode_string(buf, mount_path)?;
            encode_string(buf, config_toml)?;
        }
        ManageCommand::BackendRemove { name, mount_path } => {
            encode_u32(buf, MANAGE_CMD_BACKEND_REMOVE);
            encode_string(buf, name)?;
            encode_string(buf, mount_path)?;
        }
        ManageCommand::Restart => encode_u32(buf, MANAGE_CMD_RESTART),
        ManageCommand::Stop => encode_u32(buf, MANAGE_CMD_STOP),
        ManageCommand::GrantAdd { grant } => {
            encode_u32(buf, MANAGE_CMD_GRANT_ADD);
            encode_manage_grant(buf, grant)?;
        }
        ManageCommand::GrantRevoke { grant_id, scope } => {
            encode_u32(buf, MANAGE_CMD_GRANT_REVOKE);
            encode_i64(buf, *grant_id);
            encode_manage_scope(buf, scope)?;
        }
        ManageCommand::PtySpawn {
            shell,
            argv,
            cwd,
            env,
            cols,
            rows,
        } => {
            encode_u32(buf, MANAGE_CMD_PTY_SPAWN);
            encode_opt_string(buf, shell.as_deref())?;
            encode_string_list(buf, argv)?;
            encode_opt_string(buf, cwd.as_deref())?;
            encode_env(buf, env)?;
            encode_u32(buf, u32::from(*cols));
            encode_u32(buf, u32::from(*rows));
        }
        ManageCommand::PtyWrite { session, bytes } => {
            encode_u32(buf, MANAGE_CMD_PTY_WRITE);
            encode_u64(buf, *session);
            encode_opaque(buf, bytes)?;
        }
        ManageCommand::PtyResize {
            session,
            cols,
            rows,
        } => {
            encode_u32(buf, MANAGE_CMD_PTY_RESIZE);
            encode_u64(buf, *session);
            encode_u32(buf, u32::from(*cols));
            encode_u32(buf, u32::from(*rows));
        }
        ManageCommand::PtyKill { session, signal } => {
            encode_u32(buf, MANAGE_CMD_PTY_KILL);
            encode_u64(buf, *session);
            encode_i32(buf, *signal);
        }
        ManageCommand::ProcSpawn { argv, cwd, env } => {
            encode_u32(buf, MANAGE_CMD_PROC_SPAWN);
            encode_string_list(buf, argv)?;
            encode_opt_string(buf, cwd.as_deref())?;
            encode_env(buf, env)?;
        }
        ManageCommand::ProcSignal { session, signal } => {
            encode_u32(buf, MANAGE_CMD_PROC_SIGNAL);
            encode_u64(buf, *session);
            encode_i32(buf, *signal);
        }
        ManageCommand::ProcKill { session } => {
            encode_u32(buf, MANAGE_CMD_PROC_KILL);
            encode_u64(buf, *session);
        }
    }
    Ok(())
}

/// Encode an environment as a count followed by each `(name, value)` pair.
pub(super) fn encode_env(buf: &mut Vec<u8>, env: &[(String, String)]) -> Result<()> {
    let count = u32::try_from(env.len()).map_err(|_| anyhow::anyhow!("env length exceeds u32"))?;
    if count > MAX_EXEC_LIST_LEN {
        anyhow::bail!("env length {count} exceeds maximum {MAX_EXEC_LIST_LEN}");
    }
    encode_u32(buf, count);
    for (name, value) in env {
        encode_string(buf, name)?;
        encode_string(buf, value)?;
    }
    Ok(())
}

/// The wire discriminant for a [`ManageConfigFormat`].
pub(super) const fn manage_config_format_tag(format: ManageConfigFormat) -> u32 {
    match format {
        ManageConfigFormat::Gitignore => MANAGE_CONFIG_FORMAT_GITIGNORE,
        ManageConfigFormat::Toml => MANAGE_CONFIG_FORMAT_TOML,
        ManageConfigFormat::Yaml => MANAGE_CONFIG_FORMAT_YAML,
        ManageConfigFormat::Json => MANAGE_CONFIG_FORMAT_JSON,
    }
}

pub(super) fn encode_manage_grant(buf: &mut Vec<u8>, grant: &ManageGrant) -> Result<()> {
    encode_string(buf, &grant.grantee)?;
    encode_string(buf, &grant.capability)?;
    encode_manage_scope(buf, &grant.scope)?;
    encode_opt_string(buf, grant.expires.as_deref())?;
    Ok(())
}

pub(super) fn encode_manage_result(buf: &mut Vec<u8>, result: &ManageResult) -> Result<()> {
    match result {
        ManageResult::Ok { summary } => {
            encode_u32(buf, MANAGE_RESULT_OK);
            encode_string(buf, summary)?;
        }
        ManageResult::Err { kind, message } => {
            encode_u32(buf, MANAGE_RESULT_ERR);
            let kind_tag = match kind {
                ManageErrorKind::Unauthorised => MANAGE_ERR_UNAUTHORISED,
                ManageErrorKind::Failed => MANAGE_ERR_FAILED,
            };
            encode_u32(buf, kind_tag);
            encode_string(buf, message)?;
        }
        ManageResult::ExecSpawned { session } => {
            encode_u32(buf, MANAGE_RESULT_EXEC_SPAWNED);
            encode_u64(buf, *session);
        }
    }
    Ok(())
}

pub(super) fn decode_manage_scope(data: &[u8]) -> Result<(ManageScope, &[u8])> {
    let (tag, rest) = decode_u32(data)?;
    match tag {
        MANAGE_SCOPE_NODE => Ok((ManageScope::Node, rest)),
        MANAGE_SCOPE_FOLDER => {
            let (path, rest) = decode_string(rest)?;
            Ok((ManageScope::Folder { path }, rest))
        }
        other => anyhow::bail!("unknown manage scope tag {other}"),
    }
}

pub(super) fn decode_manage_command(data: &[u8]) -> Result<(ManageCommand, &[u8])> {
    let (tag, rest) = decode_u32(data)?;
    match tag {
        MANAGE_CMD_STATUS_READ => Ok((ManageCommand::StatusRead, rest)),
        MANAGE_CMD_PIN => {
            let (path_glob, rest) = decode_string(rest)?;
            let (recursive_flag, rest) = decode_u32(rest)?;
            Ok((
                ManageCommand::Pin {
                    path_glob,
                    recursive: recursive_flag != 0,
                },
                rest,
            ))
        }
        MANAGE_CMD_UNPIN => {
            let (path_glob, rest) = decode_string(rest)?;
            Ok((ManageCommand::Unpin { path_glob }, rest))
        }
        MANAGE_CMD_CACHE_EVICT => Ok((ManageCommand::CacheEvict, rest)),
        MANAGE_CMD_CACHE_WARM => {
            let (path_glob, rest) = decode_string(rest)?;
            Ok((ManageCommand::CacheWarm { path_glob }, rest))
        }
        MANAGE_CMD_CONFIG_PUSH => {
            let (format_tag, rest) = decode_u32(rest)?;
            let format = manage_config_format_from_tag(format_tag)?;
            let (folder, rest) = decode_string(rest)?;
            let (body, rest) = decode_string(rest)?;
            Ok((
                ManageCommand::ConfigPush {
                    format,
                    folder,
                    body,
                },
                rest,
            ))
        }
        MANAGE_CMD_POLICY_SET => {
            let (path_glob, rest) = decode_string(rest)?;
            let (max_age_secs, rest) = decode_opt_i64(rest)?;
            let (max_file_size, rest) = decode_opt_i64(rest)?;
            let (priority, rest) = decode_i32(rest)?;
            Ok((
                ManageCommand::PolicySet {
                    path_glob,
                    max_age_secs,
                    max_file_size,
                    priority,
                },
                rest,
            ))
        }
        MANAGE_CMD_BACKEND_ADD => {
            let (name, rest) = decode_string(rest)?;
            let (backend_type, rest) = decode_string(rest)?;
            let (mount_path, rest) = decode_string(rest)?;
            let (config_toml, rest) = decode_string(rest)?;
            Ok((
                ManageCommand::BackendAdd {
                    name,
                    backend_type,
                    mount_path,
                    config_toml,
                },
                rest,
            ))
        }
        MANAGE_CMD_BACKEND_REMOVE => {
            let (name, rest) = decode_string(rest)?;
            let (mount_path, rest) = decode_string(rest)?;
            Ok((ManageCommand::BackendRemove { name, mount_path }, rest))
        }
        MANAGE_CMD_RESTART => Ok((ManageCommand::Restart, rest)),
        MANAGE_CMD_STOP => Ok((ManageCommand::Stop, rest)),
        MANAGE_CMD_GRANT_ADD => {
            let (grant, rest) = decode_manage_grant(rest)?;
            Ok((ManageCommand::GrantAdd { grant }, rest))
        }
        MANAGE_CMD_GRANT_REVOKE => {
            let (grant_id, rest) = decode_i64(rest)?;
            let (scope, rest) = decode_manage_scope(rest)?;
            Ok((ManageCommand::GrantRevoke { grant_id, scope }, rest))
        }
        MANAGE_CMD_PTY_SPAWN => {
            let (shell, rest) = decode_opt_string(rest)?;
            let (argv, rest) = decode_string_list(rest)?;
            let (cwd, rest) = decode_opt_string(rest)?;
            let (env, rest) = decode_env(rest)?;
            let (cols, rest) = decode_u16(rest)?;
            let (rows, rest) = decode_u16(rest)?;
            Ok((
                ManageCommand::PtySpawn {
                    shell,
                    argv,
                    cwd,
                    env,
                    cols,
                    rows,
                },
                rest,
            ))
        }
        MANAGE_CMD_PTY_WRITE => {
            let (session, rest) = decode_u64(rest)?;
            let (bytes, rest) = decode_opaque(rest)?;
            Ok((
                ManageCommand::PtyWrite {
                    session,
                    bytes: bytes.to_vec(),
                },
                rest,
            ))
        }
        MANAGE_CMD_PTY_RESIZE => {
            let (session, rest) = decode_u64(rest)?;
            let (cols, rest) = decode_u16(rest)?;
            let (rows, rest) = decode_u16(rest)?;
            Ok((
                ManageCommand::PtyResize {
                    session,
                    cols,
                    rows,
                },
                rest,
            ))
        }
        MANAGE_CMD_PTY_KILL => {
            let (session, rest) = decode_u64(rest)?;
            let (signal, rest) = decode_i32(rest)?;
            Ok((ManageCommand::PtyKill { session, signal }, rest))
        }
        MANAGE_CMD_PROC_SPAWN => {
            let (argv, rest) = decode_string_list(rest)?;
            let (cwd, rest) = decode_opt_string(rest)?;
            let (env, rest) = decode_env(rest)?;
            Ok((ManageCommand::ProcSpawn { argv, cwd, env }, rest))
        }
        MANAGE_CMD_PROC_SIGNAL => {
            let (session, rest) = decode_u64(rest)?;
            let (signal, rest) = decode_i32(rest)?;
            Ok((ManageCommand::ProcSignal { session, signal }, rest))
        }
        MANAGE_CMD_PROC_KILL => {
            let (session, rest) = decode_u64(rest)?;
            Ok((ManageCommand::ProcKill { session }, rest))
        }
        other => anyhow::bail!("unknown manage command tag {other}"),
    }
}

/// Parse a [`ManageConfigFormat`] from its wire discriminant.
pub(super) fn manage_config_format_from_tag(tag: u32) -> Result<ManageConfigFormat> {
    match tag {
        MANAGE_CONFIG_FORMAT_GITIGNORE => Ok(ManageConfigFormat::Gitignore),
        MANAGE_CONFIG_FORMAT_TOML => Ok(ManageConfigFormat::Toml),
        MANAGE_CONFIG_FORMAT_YAML => Ok(ManageConfigFormat::Yaml),
        MANAGE_CONFIG_FORMAT_JSON => Ok(ManageConfigFormat::Json),
        other => anyhow::bail!("unknown manage config format tag {other}"),
    }
}

/// Decode a length-prefixed environment written by [`encode_env`].
pub(super) fn decode_env(data: &[u8]) -> Result<(Vec<(String, String)>, &[u8])> {
    let (count, mut rest) = decode_u32(data)?;
    if count > MAX_EXEC_LIST_LEN {
        anyhow::bail!("env length {count} exceeds maximum {MAX_EXEC_LIST_LEN}");
    }
    let mut env = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let (name, next) = decode_string(rest)?;
        let (value, next) = decode_string(next)?;
        env.push((name, value));
        rest = next;
    }
    Ok((env, rest))
}

pub(super) fn decode_manage_grant(data: &[u8]) -> Result<(ManageGrant, &[u8])> {
    let (grantee, rest) = decode_string(data)?;
    let (capability, rest) = decode_string(rest)?;
    let (scope, rest) = decode_manage_scope(rest)?;
    let (expires, rest) = decode_opt_string(rest)?;
    Ok((
        ManageGrant {
            grantee,
            capability,
            scope,
            expires,
        },
        rest,
    ))
}

pub(super) fn decode_manage_result(data: &[u8]) -> Result<(ManageResult, &[u8])> {
    let (tag, rest) = decode_u32(data)?;
    match tag {
        MANAGE_RESULT_OK => {
            let (summary, rest) = decode_string(rest)?;
            Ok((ManageResult::Ok { summary }, rest))
        }
        MANAGE_RESULT_ERR => {
            let (kind_tag, rest) = decode_u32(rest)?;
            let kind = match kind_tag {
                MANAGE_ERR_UNAUTHORISED => ManageErrorKind::Unauthorised,
                MANAGE_ERR_FAILED => ManageErrorKind::Failed,
                other => anyhow::bail!("unknown manage error kind tag {other}"),
            };
            let (message, rest) = decode_string(rest)?;
            Ok((ManageResult::Err { kind, message }, rest))
        }
        MANAGE_RESULT_EXEC_SPAWNED => {
            let (session, rest) = decode_u64(rest)?;
            Ok((ManageResult::ExecSpawned { session }, rest))
        }
        other => anyhow::bail!("unknown manage result tag {other}"),
    }
}

pub(super) fn decode_manage_request(data: &[u8]) -> Result<BepMessage> {
    let (request_id, rest) = decode_u64(data)?;
    let (command, rest) = decode_manage_command(rest)?;
    let (scope, rest) = decode_manage_scope(rest)?;
    let (token, _) = decode_opt_string(rest)?;
    Ok(BepMessage::ManageRequest {
        request_id,
        command,
        scope,
        token,
    })
}

pub(super) fn decode_manage_response(data: &[u8]) -> Result<BepMessage> {
    let (request_id, rest) = decode_u64(data)?;
    let (result, _) = decode_manage_result(rest)?;
    Ok(BepMessage::ManageResponse { request_id, result })
}
