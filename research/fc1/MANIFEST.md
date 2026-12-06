# MNF-FC1 artifact manifest

Drivers: population.json (hashed), fc1_py.py (replay), fc1_analyze.py,
fc1_ci.py, fc1_cm.py, fc1_rs.py; instruments src/mix_coder.rs p1b::fc1_dump
+ src/mnf8.rs fc1_pc01_dump (cfg(test) only; diff = the working-tree diff
captured in this commit). Held-out per-byte rows: /tmp/fc1rows (working
artifacts; hist+wire copies hashed below). Diagnostic .mnf wires in
research/fc1/tmp_rs are gitignored artifacts; their digests ride in
rs_per_fixture.csv.

| artifact | sha256 |
| --- | --- |
| fc1_analyze.py | 370e1bde56728ffe675e1b5810f990f429e861337e1fc74e8dca421879bf3bb2 |
| fc1_ci.py | bf04dd9e732e61d17e6f58f873c43854a9e662b058fc654c0d478822f299719e |
| fc1_cm.py | 8212a0bc4493f088cd7b7ad7253639737ac48eee56334b2d6085908114da6e74 |
| fc1_commit.sh | f09217b41a4201f6e3141319f7a44b2230684adf34625f543e5e88283679efff |
| fc1_py.py | 170e10f5ad32844b3077d64eebfd2d2c6de9cb59984531f0ff51475e64525e13 |
| fc1_rs.py | 45d037a535d4c2e9a2058f96adb08e215ef3a4b0f890ad380a4916cd2d16f136 |
| population.json | e76c409d00883b707a13ba1c523486509137c0198e0450346c93be265027deaa |
| evidence/autumn_192x144_s900001.b4.hist.csv | fdb78a69b617a4ea305d8e3fc4130ee535ed09dcc6f70c7acc341d7ffbc4200b |
| evidence/autumn_192x144_s900001.b4.wire.txt | d5c0eacd9a0c7946d63dd77c9866bb2614c028bfd7d52525a2bacfdccda4722d |
| evidence/autumn_192x144_s900001.b6.hist.csv | c788abaa31f1bb32aaeb88ad53cc0b2cd669182e74d2cac46c1212ef4cbce872 |
| evidence/autumn_192x144_s900001.b6.wire.txt | fcd3097a1a62f43b577d15180952a1906ed8b59fb7a0e5df4327a63e0cbe373a |
| evidence/blob_224x160.b4.hist.csv | c582b521a9400766d3a92d030a4ff3e64fff1fa0466ace4c37ec72fe2f7d9d01 |
| evidence/blob_224x160.b4.wire.txt | 36629c8b7a9216bcd496d3f00a8a0855d1c47a35f76385fd255837c84cbea2a5 |
| evidence/blob_224x160.b6.hist.csv | 1767d505cf704b621eabff02a670d257cd0e70bd55da31bb3be1cae2b173d03c |
| evidence/blob_224x160.b6.wire.txt | dd8320352cecbbf6bf1b47b83da4829d0a301934bde1263f92e5e9a8126419c7 |
| evidence/blocks_192x128.b4.hist.csv | 8c6ed272fa49f6d318c05df87d07c7ed0aa287c94afcfd036d1a74620f6dc046 |
| evidence/blocks_192x128.b4.wire.txt | 173787da7c434d1e0a9e1944dac4be39dd56ae497729eec3ca936698175c450c |
| evidence/blocks_192x128.b6.hist.csv | c9f1bf6bd943310a033a364c10b8c209b85d106accbfec4bda775f67301f0671 |
| evidence/blocks_192x128.b6.wire.txt | d33759de30d853deae8b29eae89804d5ce37f8f4d197f9e0a60f910126fecaa1 |
| evidence/cm_gate.json | afc7aa34194f455cd73dda906e6fc085e05413bced867e0fdf4f155571548ffc |
| evidence/cm_summary.json | 1f30ebd3c5ac4d67c65dee13068f0f8aa909198c95bca31c6d0200dd6389b25a |
| evidence/cm_verdicts.csv | d1780eafed43aa352d0f9bff16f25cec66ce39ea9b258a1b66519e7533047a02 |
| evidence/document_200x280.b4.hist.csv | 2cbffe5313347ddf2fc30f3d9c899742883afd8e7ec2c5f56f93683565b7875a |
| evidence/document_200x280.b4.wire.txt | b2b8dc46d5da0557dcfbe7976132034037a7dd7e8b7e1c2f5dcdfb084cd03b48 |
| evidence/document_200x280.b6.hist.csv | aaeebee2f013dc29addb441ac52930744d3bd60a68123b0b745cfc510958da0b |
| evidence/document_200x280.b6.wire.txt | 3e0561ba4e446ce4e10fc1496ea69ebd4598211e22d860b9a88108d60be64670 |
| evidence/dusk_160x120_s900003.b4.hist.csv | 4616c7071dc0bce353e0281cc09d044bdd753d23780693913219ed059f5c84fe |
| evidence/dusk_160x120_s900003.b4.idstat.json | 55ce9a52c0ea4600595312a1d68f55c549f9b61c9cead72ce82e678d76f8608a |
| evidence/dusk_160x120_s900003.b4.replay_hist.csv | 4616c7071dc0bce353e0281cc09d044bdd753d23780693913219ed059f5c84fe |
| evidence/dusk_160x120_s900003.b4.rows.csv | 8dab9a2a13ef13e453b3c2304aade96980dbf60b839b9d5cb4374b93699fac31 |
| evidence/dusk_160x120_s900003.b4.wire.txt | a860f519417315978c85bda3a9dcbc050b2d0ce0216d38a147cd6864843c6275 |
| evidence/dusk_160x120_s900003.b6.hist.csv | 422d18f6a3061493b19af01111c0ede06ded0536decc2e55b9dddf6beb65d5ec |
| evidence/dusk_160x120_s900003.b6.idstat.json | 95d22df9ba06e66f77051f4cbd44031afa5893998157cec43cd9eae19dad8586 |
| evidence/dusk_160x120_s900003.b6.replay_hist.csv | 422d18f6a3061493b19af01111c0ede06ded0536decc2e55b9dddf6beb65d5ec |
| evidence/dusk_160x120_s900003.b6.rows.csv | b2645311321daed79e09896be17dfa7ebf46c478bed4191271094e0923f737e3 |
| evidence/dusk_160x120_s900003.b6.wire.txt | 47ec8f216ec94f8c9f7c03f339903cead791106ab46f7ee1a733e8718e635d84 |
| evidence/gradient_320x240.b4.hist.csv | a4b2f1a0a730d210dcafc7430fa820cfad513f84fc501d9b10d67569082fed8f |
| evidence/gradient_320x240.b4.idstat.json | 2d45af296084faba9b17ba3e84e1802d2a459256ed6ad0f4a8049a34fe34f5c0 |
| evidence/gradient_320x240.b4.replay_hist.csv | 5f2619f8c0ca8a595a94d0003cd0cab40fd7e5c1d21bcddf710cde993aa0c259 |
| evidence/gradient_320x240.b4.rows.csv | a5e83761f359dcf15ffeeaf029ac6edcfa21f018814c6658c911d4df17ce3498 |
| evidence/gradient_320x240.b4.wire.txt | e51039214ce6dce1829644a9d8dcf617679936fa7896e7e20762f78a0c9b04dd |
| evidence/gradient_320x240.b6.hist.csv | 0e5420b866f59741bc6203e59a72f436f2c081fa623c1b62d577e8e3ea20a48d |
| evidence/gradient_320x240.b6.idstat.json | 2155d9bdb34dc5ccae2d9c80939eb588126eebbf486ac70b029661018e34e005 |
| evidence/gradient_320x240.b6.replay_hist.csv | ccd2e2d92df9ae2768f3e19bb8dc1c8c0362640436bf8b7d7492fd6e2b0179bb |
| evidence/gradient_320x240.b6.rows.csv | aaf9e31960a459a00ad7c556465393f6f0c0ee7f2557c073c58baf8917eaadf9 |
| evidence/gradient_320x240.b6.wire.txt | 4f62c9e8b8e140dfc9849857ad7c3036473f4c891ed65af221f0bd5e546fad8a |
| evidence/id_summary.json | b9b5f4d44e77d37ecac8806e670bfcb1c01c91c2789365bbe021212f980657df |
| evidence/ocean_192x144_s900007.b4.hist.csv | f45f1e2fcf658710263e81d6b4435a82a0b869769ab86c79866ec39be5b18bc9 |
| evidence/ocean_192x144_s900007.b4.wire.txt | 6099bdd5e6bf1f4c71331dc802a0d335b94037f6bb5862e4f734dcb4024904c4 |
| evidence/ocean_192x144_s900007.b6.hist.csv | 2521b5d08da29fb37be7f8a389734c01c2e155cc7d90a5fd5e81c3acf1dee2f2 |
| evidence/ocean_192x144_s900007.b6.wire.txt | aaaa5f6a52887ee73e1a05385b82b652abae95518cb45ec1262d3d2b10a504f5 |
| evidence/pc01_validation.csv | 6803bed4db9fd4baa185ca280f2afb9c07fed59de391180910254880ee1dcc58 |
| evidence/pc01_verdict.json | 80154fb93cc185393ab4b5b1cd4bbdd993274b825e588611d4c06c0451cdefa4 |
| evidence/poster_208x144.b4.hist.csv | fa6ea9524d8bd5e4b64f8a723aa895b9b9ad31fccaf533b2a73fef69170e28a7 |
| evidence/poster_208x144.b4.wire.txt | 94d60d1d5dc120465f1d6d40cf982d327ee217f975d94895f159491be717c192 |
| evidence/poster_208x144.b6.hist.csv | 1a5cdf062672d90d8c342bab2b4543e41ed39224bceb87f9967cd94ef79641b3 |
| evidence/poster_208x144.b6.wire.txt | e5607846a2dbac97662830a791472b659edcc41ea7ecf2128f46c29a33cc2075 |
| evidence/rs_per_fixture.csv | 3e33c19df766678312f01e2d662617682b187fb3d18208c345ce623bed28ad9b |
| evidence/rs_summary.json | 5dc1e3c6c03ba264d59ff6658f7e0e3cad8915b023ec3b882d9e6e40855b680d |
| evidence/rs_tau.json | 30e6f7a424623141cb65e59a9e059fed68e1d3ef9a6f4b039f0e0b6cf8139ae2 |
| evidence/sand_160x120_s900000.b4.hist.csv | 0b60d742b091f93ca4abade8ec847a489d6925e83d8741d29a0df3354eabb001 |
| evidence/sand_160x120_s900000.b4.wire.txt | 96ad4c9a4a52413317f244fca607f29a8e0f878efb193e755d9e71183819c012 |
| evidence/sand_160x120_s900000.b6.hist.csv | 989bd2896455352a4dfec4577de36f2abcb8311ee82d1a47b48fa392124a938c |
| evidence/sand_160x120_s900000.b6.wire.txt | e2fb160ead6cbc7c9a01682659a223746760c9dfb788aae0e5ac776931a74588 |
| evidence/slate_192x144_s900004.b4.hist.csv | dcc84ac0f28ecba153163810a92d49fd980a5a0a3bf1e0c54cd72831457f5729 |
| evidence/slate_192x144_s900004.b4.wire.txt | 9446236328302e2af87a6fc4a85124522664a0f6cf948674d1e59bbb281a5d9f |
| evidence/slate_192x144_s900004.b6.hist.csv | 52dcb50cd0ea15eba2133b890840fe0f6a32d3fe51324c8c11ddae0ad6d760d8 |
| evidence/slate_192x144_s900004.b6.wire.txt | bfdaff6b3db487af0362cbccc4c3780c28ea8f58a29de0c4700220da246d0417 |
| evidence/slate_224x160_s900008.b4.hist.csv | 071a6c5dbb4e9ef2d6cdb68bede3369df2576240502bf035adeef4a6df3ef0cd |
| evidence/slate_224x160_s900008.b4.wire.txt | e31ac96cb93d1f6928e7cf0518ae321d7fcf5c1872ef08f5402e187297390cc8 |
| evidence/slate_224x160_s900008.b6.hist.csv | 22dfda7b51b39056009c6f759f2632f823690e50d3771bb51f9b650cbe157605 |
| evidence/slate_224x160_s900008.b6.wire.txt | 3adfbea119cda22b6f60953d5a1dfbd5f98061f7c04f6af08368c64c462e5aaa |
| evidence/solid_256x256.b4.hist.csv | ae01da556d7e7e48acc2dea75ee03e1266a1b43121d0b6e4b4eb5a06c776e0ba |
| evidence/solid_256x256.b4.idstat.json | 4dd4bba2ae2b837e9f79c2e21f5eb73c07af4b1b285a705e269cbb6621aabcf2 |
| evidence/solid_256x256.b4.replay_hist.csv | ae01da556d7e7e48acc2dea75ee03e1266a1b43121d0b6e4b4eb5a06c776e0ba |
| evidence/solid_256x256.b4.rows.csv | 561074a4c855570746fd05a584f05f35287e4cbfd9817c60e9bedbea10ae3c0e |
| evidence/solid_256x256.b4.wire.txt | c5baa2977d74c91e4549e1b0f0be331761c8b4eb910feb9dfb6f91bbc53fa174 |
| evidence/solid_256x256.b6.hist.csv | ec3806bba9c2f93184c267e16d41eeed0376db7d679064963d4216e7f92a3e23 |
| evidence/solid_256x256.b6.idstat.json | 36e1dbe659a2d87db86a1798a556f282b48c34672d4e7ca978befbe7733aaa40 |
| evidence/solid_256x256.b6.replay_hist.csv | ec3806bba9c2f93184c267e16d41eeed0376db7d679064963d4216e7f92a3e23 |
| evidence/solid_256x256.b6.rows.csv | 2ff0fb7fd77c43d58235cd9359593a45f31b2ecff51a979114c6e3c1c4d08e98 |
| evidence/solid_256x256.b6.wire.txt | b61ebd7ef23174f2864dc981387601e9d06df48c9694e53d365f1889cc379bd3 |
| evidence/stone_160x120_s900006.b4.hist.csv | 3e1e6e5b74a5bec417b790f1d40687c9f81191993b96ede66a8852c281a0ac72 |
| evidence/stone_160x120_s900006.b4.wire.txt | 845de50a4b02303edd3774b36e7457769423ee2b2def1711faf73de76cab9852 |
| evidence/stone_160x120_s900006.b6.hist.csv | 301eb79a635fb5ccedd0c51c247989e600528786b9f12c3de4c0a920279cc772 |
| evidence/stone_160x120_s900006.b6.wire.txt | 781d43142011a8813d501be2b24934978c291c90800c1f205d7f11dcbe77c9cf |
| evidence/terrain_160x120_s900009.b4.hist.csv | e0c73bb6632f5f753cd69e0ffc79bada28a6683006c1da93cb52e95bcec68583 |
| evidence/terrain_160x120_s900009.b4.wire.txt | 8d258fc90b657524e2b79aae2be83c592a416a5816dfc933a394b5f1086b7f83 |
| evidence/terrain_160x120_s900009.b6.hist.csv | 2930fcdcb3787ca319a57fc9aaf7553b5661464ed5778a9a04b2352b060cbdac |
| evidence/terrain_160x120_s900009.b6.wire.txt | 9d294ec3ef562da6c2c392375c571ffea0bdc3003d885967768258560d75959a |
| evidence/terrain_224x160_s900005.b4.hist.csv | 4fcd767ff23cf8b231f7fd04de55b638f62b401f77a17598fbd090faa498807b |
| evidence/terrain_224x160_s900005.b4.wire.txt | 1885a9f7e3596f12d672863b0925c156ffeb3d7f31e2164fd3537ccee0896764 |
| evidence/terrain_224x160_s900005.b6.hist.csv | f98db730762f282d6ada5013fb4b6eb3c159055bad237a5eef7bdbb33023e611 |
| evidence/terrain_224x160_s900005.b6.wire.txt | 31e058862f84d551ba57c585640a968a23c97da9b99a173da4c667dbbc40e802 |

(39 uncommitted diagnostic .mnf wires excluded)
