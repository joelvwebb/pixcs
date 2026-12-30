<?php
// The list behind the server browser of the game. A host gives an address on the admin page of the server; this asks that address itself for /info,
// and shows it only while it answers there and says that it wants to be seen. GET: the list as JSON. POST: an address, answered in words.
const KEEP = 604800, FRESH = 60, MOST = 200, PER_VISITOR = 5;      // seconds a silent server is remembered, seconds between two looks, servers, and servers from one connection
$file = getenv('PIXCS_LIST') ?: dirname(__DIR__).'/pixcs-servers.json';

function reply(string $kind, string $s, int $code = 200): never { http_response_code($code); header("Content-Type: $kind; charset=utf-8"); header('Content-Length: '.strlen($s)); header('Cache-Control: no-store'); header('Access-Control-Allow-Origin: *'); header('X-Content-Type-Options: nosniff'); echo $s; exit; }
/** An address as the game writes it, split up, or null. Only places out on the internet count, so that nobody can use this to look into a network. */
function place(string $at): ?array {
    if (!preg_match('~^(https?)://([a-z0-9](?:[a-z0-9.-]{0,250}[a-z0-9])?)(?::(\d{1,5}))?$~D', $at, $m) || !str_contains($m[2], '.')) return null;
    $port = (int) ($m[3] ?? ($m[1] == 'https' ? 443 : 80)); if ($port > 65535 || $port < 1024 && $port != 80 && $port != 443) return null;
    $ip = filter_var($m[2], FILTER_VALIDATE_IP) ? $m[2] : gethostbyname($m[2]);
    return filter_var($ip, FILTER_VALIDATE_IP, FILTER_FLAG_IPV4 | FILTER_FLAG_NO_PRIV_RANGE | FILTER_FLAG_NO_RES_RANGE) ? [$m[2], $port, $ip] : null;
}
/** What the servers at these addresses say about themselves, all asked at once. */
function look(array $all): array {
    $many = curl_multi_init(); $lines = []; $got = []; $out = [];
    foreach ($all as $at) { if (!$p = place($at)) continue; $got[$at] = ''; $c = curl_init("$at/info");
        curl_setopt_array($c, [CURLOPT_RESOLVE => ["$p[0]:$p[1]:$p[2]"], CURLOPT_PROTOCOLS => CURLPROTO_HTTP | CURLPROTO_HTTPS, CURLOPT_FOLLOWLOCATION => false, CURLOPT_PROXY => '', CURLOPT_CONNECTTIMEOUT => 4, CURLOPT_TIMEOUT => 6, CURLOPT_USERAGENT => 'PixCS server list', CURLOPT_WRITEFUNCTION => function ($c, $s) use (&$got, $at) { $got[$at] .= $s; return strlen($got[$at]) > 2000 ? 0 : strlen($s); }]);
        curl_multi_add_handle($many, $c); $lines[$at] = $c; }
    do { curl_multi_exec($many, $busy); if ($busy) curl_multi_select($many, 0.5); } while ($busy);
    foreach ($lines as $at => $c) { if (curl_getinfo($c, CURLINFO_RESPONSE_CODE) == 200 && ($i = tidy(json_decode($got[$at], true), $at))) $out[$at] = $i; curl_multi_remove_handle($many, $c); }
    return $out;
}
function tidy(mixed $i, string $at): ?array {
    // the port of a server at home has no https, though many hosts write it: the same name and port is the same server
    $bare = fn ($s) => is_string($s) ? preg_replace('~^https?://~', '', $s) : null; if (!is_array($i) || $bare($i['at'] ?? null) !== $bare($at)) return null;
    foreach (['version' => 12, 'name' => 40, 'scenario' => 20] as $k => $n) if (!is_string($i[$k] ?? null) || !preg_match("~^[ -\\~]{1,$n}$~D", $i[$k])) return null;
    foreach (['pilots', 'most'] as $k) if (!is_int($i[$k] ?? null) || $i[$k] < 0 || $i[$k] > 24) return null;
    return ['version' => $i['version'], 'name' => $i['name'], 'scenario' => $i['scenario'], 'merge' => !empty($i['merge']), 'pilots' => $i['pilots'], 'most' => $i['most'], 'locked' => !empty($i['locked']), 'at' => $at];
}
/** Change the list while nobody else does. */
function change(callable $f): mixed { global $file; $h = fopen($file, 'c+') ?: reply('text/plain', 'The list is not there at the moment.', 503); flock($h, LOCK_EX); $d = json_decode(stream_get_contents($h), true) ?: ['looked' => 0, 'salt' => bin2hex(random_bytes(8)), 'asks' => [], 'servers' => []]; $r = $f($d); $s = json_encode($d); rewind($h); ftruncate($h, 0); fwrite($h, $s); fflush($h); flock($h, LOCK_UN); fclose($h); return $r; }

$now = time();
if ($_SERVER['REQUEST_METHOD'] == 'POST') {
    $at = file_get_contents('php://input', false, null, 0, 300);
    $who = change(function (&$d) use ($now) { $w = substr(hash('sha256', $d['salt'].$_SERVER['REMOTE_ADDR']), 0, 16); $d['asks'] = array_filter($d['asks'], fn ($t) => $t > $now - 5); if (isset($d['asks'][$w])) return null; $d['asks'][$w] = $now; return $w; });
    if (!$who) reply('text/plain', 'One moment. Try again in a few seconds.', 429);
    if (!place($at)) reply('text/plain', 'That address cannot be reached from the internet.', 400);
    $both = [$at]; if (preg_match('~^https://.+:\d+$~D', $at)) $both[] = 'http'.substr($at, 5); $got = look($both); foreach ($both as $a) if ($i = $got[$a] ?? null) { $at = $a; break; }
    if (!$i) reply('text/plain', 'The website could not reach your server at that address, so it is not in the list yet. Check the tunnel or the port of your router.', 400);
    $full = change(function (&$d) use ($at, $i, $who, $now) { $mine = count(array_filter($d['servers'], fn ($s, $k) => $s['who'] == $who && $k != $at, ARRAY_FILTER_USE_BOTH)); if ($mine >= PER_VISITOR || count($d['servers']) >= MOST && !isset($d['servers'][$at])) return true; $d['servers'][$at] = ['info' => $i, 'seen' => $now, 'on' => true, 'who' => $who]; return false; });
    reply('text/plain', $full ? 'The list is full.' : "Your server is in the list as $at.", $full ? 400 : 200);
}
$old = change(function (&$d) use ($now) { if ($d['looked'] > $now - FRESH) return []; $d['looked'] = $now; return array_keys($d['servers']); });
if ($old) { $new = look($old); change(function (&$d) use ($old, $new, $now) { foreach ($old as $at) { if (!isset($d['servers'][$at])) continue; $s = &$d['servers'][$at]; if (isset($new[$at])) [$s['info'], $s['seen'], $s['on']] = [$new[$at], $now, true]; else { $s['on'] = false; if ($s['seen'] < $now - KEEP) unset($d['servers'][$at]); } unset($s); } }); }
$list = change(fn (&$d) => array_values(array_map(fn ($s) => $s['info'], array_filter($d['servers'], fn ($s) => $s['on'])))); usort($list, fn ($a, $b) => $b['pilots'] <=> $a['pilots'] ?: strcmp($a['name'], $b['name']));
reply('application/json', json_encode($list));
