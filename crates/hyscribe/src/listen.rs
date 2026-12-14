// SPDX-License-Identifier: AGPL-3.0-or-later

//! The server's listening socket.

use std::net::SocketAddr;

use socket2::{Domain, Protocol, Socket, Type};

/// A listener on `address`. `::` takes IPv4 connections too wherever the
/// system allows it, whatever its default (`net.ipv6.bindv6only`): a platform
/// that probes the site over IPv6 and a proxy that reaches it over IPv4
/// both connect.
pub(crate) fn bind(address: SocketAddr) -> std::io::Result<tokio::net::TcpListener> {
    let socket = Socket::new(
        Domain::for_address(address),
        Type::STREAM,
        Some(Protocol::TCP),
    )?;
    if address.is_ipv6() && address.ip().is_unspecified() {
        socket.set_only_v6(false)?;
    }
    // As tokio's own bind: a restart does not wait out connections closing.
    #[cfg(unix)]
    socket.set_reuse_address(true)?;
    socket.set_nonblocking(true)?;
    socket.bind(&address.into())?;
    socket.listen(1024)?;
    tokio::net::TcpListener::from_std(socket.into())
}

#[cfg(test)]
mod tests;
